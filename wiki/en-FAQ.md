# FAQ

**Does SE Designer change my game files?** No. Game data is only read. Blueprints are written only when you save; a
backup is made first and the game's cache file (`bp.sbcB5`) is deleted so the game sees the change.

**Is everything kept when saving?** Yes – even parts SE Designer doesn't know stay unchanged.

**Windows?** Windows packages are built too but are untested so far. Feedback is welcome.

**Found a bug?** Please report it as an [issue](https://github.com/Marcel1853/se-designer/issues).

**How do I remove SE Designer completely?** Use **Settings → Remove SE Designer completely** to delete all of its
own folders (settings, backups, caches), then uninstall the program: `.deb` with `sudo apt remove se-designer`, `.rpm`
with `sudo dnf remove se-designer`, delete the AppImage; on Windows via “Apps” with “Delete app data” ticked. Your
blueprints are kept.

**Does SE Designer go online?** Only for the update check: it queries the release list on GitHub, without personal
data. Can be switched off under **Settings → Version and updates**.
