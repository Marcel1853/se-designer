// Einstellungskarte „MCP-Server für KI-Programme“: live in der App an/aus, Port, fertige Befehle zum Eintragen.
import { api, type McpStatus, type Settings } from "../api";
import { h } from "../dom";
import { t } from "../i18n";

export function mcpBox(s: Settings, save: (s: Settings) => Promise<void>): HTMLElement {
  const box = h("div", { class: "mcp-box" }, h("p", { class: "hint" }, t("settings.mcp.intro")));
  const on = h("input", { type: "checkbox", checked: !!s.mcpEnabled });
  const port = h("input", { type: "number", min: "1024", max: "65535", value: String(s.mcpPort ?? 47863), class: "mcp-port" });
  const status = h("div", { class: "mcp-status" });
  const show = (st: McpStatus) => {
    const cmd = (text: string) => h("code", { class: "mcp-cmd" }, text);
    status.replaceChildren(
      st.error ? h("p", { class: "warn" }, t("settings.mcp.error", { port: st.port, error: st.error }))
        : h("p", { class: st.running ? "ok small" : "hint small" }, st.running ? t("settings.mcp.running", { url: st.url }) : t("settings.mcp.off")),
      h("p", { class: "small" }, t("settings.mcp.liveCmd")), cmd(`claude mcp add --transport http se-designer ${st.url}`),
      h("p", { class: "small" }, t("settings.mcp.stdioCmd")), cmd(`claude mcp add se-designer -- "${st.exe ?? "se-designer"}" --mcp`),
    );
  };
  const refresh = () => void api.mcpStatus().then(show).catch(() => {});
  const apply = async () => {
    s.mcpEnabled = on.checked;
    const p = Number(port.value);
    s.mcpPort = p >= 1024 && p <= 65535 ? p : null;
    await save(s);
    refresh();
  };
  on.addEventListener("change", () => void apply());
  port.addEventListener("change", () => void apply());
  box.append(
    h("label", { class: "check" }, on, t("settings.mcp.enable")),
    h("label", { class: "field" }, t("settings.mcp.port"), port),
    status,
    h("p", { class: "hint small" }, t("settings.mcp.safety")),
  );
  refresh();
  return box;
}
