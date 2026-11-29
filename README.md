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
- **Mods** are supported; DLC blocks only if you own the DLC.
- English and German.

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

## Contributing

Bug reports, ideas and pull requests are welcome – please open an
[issue](https://github.com/Marcel1853/se-designer/issues) or a pull request.

## Building

Install Rust (stable), Node.js 22 and the Tauri prerequisites ([tauri.app](https://tauri.app)), then:

```sh
npm ci
cargo install tauri-cli --version "^2" --locked
cd crates/app && cargo tauri build
```

## License

All rights reserved – not open source. Viewing, using, building for yourself and submitting contributions is
allowed; distributing modified versions or passing it off as your own is not. See [LICENSE](LICENSE) (German).

Space Engineers is a trademark of Keen Software House. SE Designer is an unofficial fan tool.
