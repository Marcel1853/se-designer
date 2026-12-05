# SE Designer

Blueprint editor for **Space Engineers** – plan, view and edit ships, rovers and stations outside the game.
[Deutsch](README.de.md)

## Features

- **Open and edit blueprints**: place, rotate, mirror, paint and copy blocks – with undo. Saving is lossless and a
  backup is made before overwriting.
- **Real 3D models** of the game's blocks, symmetry mode and mount points like in the game.
- **Physics**: mass, centre of mass, thrust per direction, hovering on planets, power, hydrogen, gyroscopes, rovers.
- **Airtightness**: rooms, leaks, fill times, oxygen tanks.
- **Build guide**: layer by layer or step by step, bill of materials, export.
- **All terminal settings** of blocks, fill inventories, edit scripts.
- **Areas** made visible: sensors, safe zones, drill mining range.
- **Mods** are supported; DLC blocks only if you own the DLC.
- **MCP server** for AI programs (e.g. Claude Code): an AI builds on the open blueprint while you watch – live, with
  the same rules and undo, or without a window via `--mcp`
  ([wiki](https://github.com/Marcel1853/se-designer/wiki/en-MCP-Server)).
- **Your own key bindings** (keys and mouse) and a **fly mode** (W/A/S/D) to move through large stations.
- **Logs and bug reports** built in: app log, AI call log, crash reports, one-click bug report.
- English and German.

## Screenshots

![Editor with real models](assets/screenshots/en/editor.png)

| | |
|---|---|
| ![Look inside](assets/screenshots/en/schnitt.gif)<br>**Look inside** – hide layers, outline stays | ![Build guide](assets/screenshots/en/anleitung.gif)<br>**Build guide** – layer by layer |
| ![Physics](assets/screenshots/en/physik.png)<br>**Physics** – thrust, weight, hovering, power | ![Block catalog](assets/screenshots/en/katalog-vorschau.gif)<br>**Block catalog** with 3D preview |
| ![Mods](assets/screenshots/en/mods.png)<br>**Mods** – load order like in the game | ![Settings](assets/screenshots/en/einstellungen.png)<br>**Settings** – language, owned DLCs |

Full guide in the [wiki](https://github.com/Marcel1853/se-designer/wiki).

## Requirements

- An installed copy of **Space Engineers** (Steam). SE Designer only reads the game data and ships no game files.
- Linux or Windows 10/11. **Windows is untested so far.**

## Installation

Download the file for your system from [Releases](https://github.com/Marcel1853/se-designer/releases):

| File | For |
|---|---|
| `.deb` | Ubuntu, Debian, Linux Mint, Pop!_OS |
| `.rpm` | Fedora, openSUSE |
| `.AppImage` | any Linux distribution (make executable and run) |
| `.exe` / `.msi` | Windows |

On first start SE Designer looks for the game installation itself; otherwise set the path under *Settings*.

## Updates

SE Designer checks on start whether there is a new version on GitHub and installs it with one click if you want
(*Settings → Version and updates*, can be switched off there). Otherwise the program works offline.

## Uninstalling

Use *Settings → Remove SE Designer completely* to delete all program data, then uninstall the program
(`sudo apt remove se-designer`, `sudo dnf remove se-designer`, delete the AppImage, on Windows via “Apps” with
“Delete app data”). Nothing is left behind; your blueprints are kept.

## Contributing

Bug reports, ideas and pull requests are welcome – please open an
[issue](https://github.com/Marcel1853/se-designer/issues) or a pull request. Inside the app, the **Logs** window has
**Create bug report**, **Report on GitHub** and **Suggest an idea**. What changed: [changelog](CHANGELOG.en.md)
([Deutsch](CHANGELOG.md)).

## Building

Install Rust (stable), Node.js 22 and the Tauri prerequisites ([tauri.app](https://tauri.app)), then:

```sh
npm ci
cargo install tauri-cli --version "^2" --locked
cd crates/app && cargo tauri build
```

## License

All rights reserved – not open source. Viewing, using, building for yourself and submitting contributions is
allowed; distributing modified versions or passing it off as your own is not. See [LICENSE](LICENSE).

Space Engineers is a trademark of Keen Software House. SE Designer is an unofficial fan tool.
