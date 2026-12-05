# Logs and bug reports

The **Logs** button at the top right opens a window over the workspace – any time, even while editing. Esc or ×
closes it.

| Page | Contents |
|---|---|
| **App** | start with version and system, warnings and errors, including errors of the interface |
| **MCP server** | every call by an AI program: time, tool, arguments (shortened), result, duration; live server start/stop, rejected calls |
| **Crashes** | one report per crash with error message, code location and version |

The view updates live. The filter shows everything, warnings and errors, or errors only. **Copy** takes the visible
lines, **Open folder** shows the files.

If SE Designer crashed last time, it asks on the next start whether you want to see the report; the button then shows
the number of new reports.

## Reporting a bug

1. **Create bug report** writes `fehlerbericht-<time>.txt` to the logs folder: version, system, key settings, the latest
   crash reports and the last lines of both logs. Your home folder becomes `~` and your user name `<user>`; no
   blueprint contents.
2. **Report on GitHub** opens the new-issue page in your browser with a template. You submit it yourself and drag the
   bug report in – SE Designer uploads nothing on its own.

## Files

In SE Designer's data folder under `logs/` (Linux: `~/.local/share/de.marcel.sedesigner/logs`): `se-designer.log`,
`mcp.log` (about 1 MB each at most, the previous file stays as `.1`), `absturz-*.log` (crash), `fehlerbericht-*.txt`
(bug report). `se-designer --mcp` (no window) writes here too.
