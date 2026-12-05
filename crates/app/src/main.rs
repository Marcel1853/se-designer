// Unter Windows im Release kein zusätzliches Konsolenfenster
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // MCP-Server ohne Fenster für KI-Programme (stdin/stdout)
    if std::env::args().any(|a| a == "--mcp") {
        return se_designer_lib::run_mcp();
    }
    se_designer_lib::run()
}
