//! Der Server wie ein KI-Programm bedient (JSON-RPC-Nachrichten): neue Blaupause, Hülle füllen, Cockpit und
//! Triebwerk setzen, Physik, Undo, Speichern – alles in einem Wegwerf-Ordner.

use se_mcp::{handle, Config, Standalone};
use serde_json::{json, Value};
use std::path::PathBuf;

struct Client {
    server: Standalone,
    id: u64,
}

impl Client {
    fn send(&mut self, msg: Value) -> Option<Value> {
        // wie über die Leitung: als Text hin und zurück
        let msg: Value = serde_json::from_str(&msg.to_string()).unwrap();
        handle(&mut self.server, &msg).map(|r| serde_json::from_str(&r.to_string()).unwrap())
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let v = self.send(json!({ "jsonrpc": "2.0", "id": self.id, "method": method, "params": params })).unwrap();
        assert_eq!(v["id"], self.id);
        v
    }

    /// Werkzeug aufrufen; Ok = Ergebnis als JSON, Err = Fehlertext
    fn tool(&mut self, name: &str, args: Value) -> Result<Value, String> {
        let r = self.request("tools/call", json!({ "name": name, "arguments": args }));
        let text = r["result"]["content"][0]["text"].as_str().unwrap().to_string();
        if r["result"]["isError"] == true { Err(text) } else { Ok(serde_json::from_str(&text).unwrap()) }
    }
}

fn game_data() -> Option<PathBuf> {
    std::env::var_os("SE_GAME_DIR").map(PathBuf::from).or_else(|| se_core::paths::detect().game_data)
}

#[test]
fn ki_baut_ein_schiff() {
    let Some(game) = game_data() else {
        eprintln!("Space Engineers nicht gefunden – Test übersprungen");
        return;
    };
    let dir = std::env::temp_dir().join(format!("se-mcp-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("blueprints/local")).unwrap();
    let cfg = Config { game_data: Some(game), blueprints: vec![dir.join("blueprints")], backups: dir.join("backups"), owned_dlcs: Some(vec![]), check_mounts: true, ..Default::default() };
    let mut c = Client { server: Standalone::with_config(cfg), id: 0 };

    let init = c.request("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }));
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert!(init["result"]["instructions"].as_str().unwrap().contains("Forward"));
    assert!(c.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
    let tools = c.request("tools/list", json!({}));
    assert!(tools["result"]["tools"].as_array().unwrap().len() >= 15);
    assert_eq!(c.request("nicht/da", json!({}))["error"]["code"], -32601);

    // ohne Blaupause: verständlicher Fehler
    assert!(c.tool("place_blocks", json!({ "blocks": [] })).unwrap_err().contains("no blueprint open"));

    let found = c.tool("search_blocks", json!({ "query": "LargeBlockArmorBlock", "grid_size": "Large" })).unwrap();
    assert_eq!(found["blocks"][0]["id"], "CubeBlock/LargeBlockArmorBlock");
    let cockpit = c.tool("block_info", json!({ "id": "Cockpit/LargeBlockCockpitSeat" })).unwrap();
    assert!(cockpit["mass_kg"].as_f64().unwrap() > 0.0);

    c.tool("new_blueprint", json!({ "name": "KI Test", "grid_size": "Large" })).unwrap();
    // Boden 5×1×5, dann Hülle 5×3×5 (hohl) darüber
    let r = c.tool("fill_box", json!({ "id": "CubeBlock/LargeBlockArmorBlock", "from": [0, 0, 0], "to": [4, 0, 4], "color": "#3366cc" })).unwrap();
    assert_eq!(r["placed"], 25);
    let r = c.tool("fill_box", json!({ "id": "CubeBlock/LargeBlockArmorBlock", "from": [0, 1, 0], "to": [4, 3, 4], "hollow": true })).unwrap();
    assert_eq!(r["placed"], 75 - 9);
    assert_eq!(r["blocks_total"], 25 + 66);
    // belegte Zelle → Fehler mit Code
    let e = c.tool("place_blocks", json!({ "blocks": [{ "id": "CubeBlock/LargeBlockArmorBlock", "min": [0, 0, 0] }] })).unwrap_err();
    assert!(e.contains("overlap"), "{e}");
    // Cockpit innen auf den Boden, Triebwerk unten (schiebt nach oben: forward = Down)
    c.tool("place_blocks", json!({ "blocks": [{ "id": "Cockpit/LargeBlockCockpitSeat", "min": [2, 2, 2] }] })).unwrap();
    let thr = c.tool("search_blocks", json!({ "query": "LargeBlockLargeThrust", "grid_size": "Large" })).unwrap();
    let thr_id = thr["blocks"][0]["id"].as_str().unwrap().to_string();
    // Größe [x, y, z] im Block; mit forward = Down, up = Forward liegt die Block-Z-Achse senkrecht
    let size = c.tool("block_info", json!({ "id": thr_id })).unwrap()["size"].clone();
    let h = size[2].as_i64().unwrap();
    c.tool("place_blocks", json!({ "blocks": [{ "id": thr_id, "min": [1, -h, 1], "forward": "Down", "up": "Forward" }] })).unwrap();
    let info = c.tool("blueprint_info", json!({})).unwrap();
    assert_eq!(info["grids"][0]["grid_size"], "Large");
    assert!(info["unsaved"] == true);

    let phys = c.tool("analyze_physics", json!({ "planet": "EarthLike", "up": "up" })).unwrap();
    assert!(phys["massKg"].as_f64().unwrap() > 50_000.0, "{phys}");
    assert!(phys["issues"].is_array());
    let up = phys["directions"].as_array().unwrap().iter().find(|d| d["dir"] == "up").unwrap();
    assert!(up["thrustN"].as_f64().unwrap() > 0.0, "Triebwerk schiebt nicht nach oben: {up}");

    // anmalen per Quader, Undo/Redo
    let p = c.tool("paint_blocks", json!({ "from": [0, 0, 0], "to": [4, 0, 4], "color": "#ff0000" })).unwrap();
    assert!(p["painted"].as_u64().unwrap() >= 25);
    c.tool("undo", json!({})).unwrap();
    c.tool("redo", json!({})).unwrap();
    let list = c.tool("list_blocks", json!({ "from": [2, 2, 2], "to": [2, 2, 2] })).unwrap();
    assert_eq!(list["blocks"][0]["id"], "Cockpit/LargeBlockCockpitSeat");

    // speichern: neu, dann überschreiben (mit Backup im Testordner)
    let saved = c.tool("save_blueprint_as", json!({ "name": "KI Test" })).unwrap();
    let path = PathBuf::from(saved["saved"].as_str().unwrap());
    assert!(path.starts_with(dir.join("blueprints/local")) && path.is_file());
    c.tool("remove_blocks", json!({ "indices": [0] })).unwrap();
    let again = c.tool("save_blueprint", json!({})).unwrap();
    assert!(again["backup"].as_str().unwrap().starts_with(dir.join("backups").to_str().unwrap()));
    // ungespeicherte Änderung schützt vor dem Öffnen, discard_changes erlaubt es
    c.tool("remove_blocks", json!({ "indices": [0] })).unwrap();
    assert!(c.tool("open_blueprint", json!({ "path": path.parent().unwrap() })).unwrap_err().contains("unsaved"));
    let reopened = c.tool("open_blueprint", json!({ "path": path.parent().unwrap(), "discard_changes": true })).unwrap();
    assert_eq!(reopened["blocks_total"], info["blocks_total"].as_u64().unwrap() - 1);
    let _ = std::fs::remove_dir_all(&dir);
}
