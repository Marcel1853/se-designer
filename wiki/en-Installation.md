# Installation

1. Download the file for your system from [Releases](https://github.com/Marcel1853/se-designer/releases):
   `.deb` (Ubuntu, Debian, Mint), `.rpm` (Fedora, openSUSE), `.AppImage` (any Linux), `.exe`/`.msi` (Windows,
   untested so far).
2. Install it – for the AppImage: right-click → Properties → “Allow executing as program” (or `chmod +x`).
3. Start it. SE Designer looks for Space Engineers in your Steam libraries. If it can't find it, set the folder
   `SpaceEngineers/Content/Data` under **Settings → Paths**.

You need an installed copy of Space Engineers. SE Designer only reads the game data – no game files are shipped or
changed. It finds your blueprints in the game's usual blueprint folder (also under Proton) and in the workshop folder.

![Settings](https://raw.githubusercontent.com/Marcel1853/se-designer/main/assets/screenshots/en/einstellungen.png)

## Updates

**Settings → Version and updates** shows your version. SE Designer checks on start whether there is a new one on
GitHub (can be switched off) and shows “Update x.y.z” at the top. One click installs it: the AppImage replaces itself
and restarts, `.deb`/`.rpm` open in your software manager, on Windows the installer starts.
