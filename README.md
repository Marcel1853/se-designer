# SE Designer

*[Deutsche Version](README.de.md)*

Blueprint editor for **Space Engineers**: plan, build and check ships and stations outside the game.
Will it lift off on planet X? Is there enough thrust in every direction? What does it cost to build?

> **Status: phase 3 of 7.** Game data, block catalog, mods, blueprints (open, view, save losslessly) and the
> editor are done. Calculations and build guide follow in the next phases.

## What works so far

- **Blueprints**: open local and workshop blueprints and view them in 3D (placeholder boxes with correct size,
  orientation and color, all grids and subgrids). Saving is lossless, with automatic backup.
- **Editor**: place, delete, rotate, mirror (game rules), copy/paste blocks, undo/redo, new blueprints.
  Blender-style camera.
- **DLCs**: set which DLCs you own. Catalog and blueprints show what you can build; blocks from missing DLCs
  cannot be placed.
- **Block catalog**: all blocks from the game and from active mods, searchable, with grid size, dimensions,
  mass (from components), component list and source.
- **Mods**: enable them, set the load order or take the mod list of a world. Later mods override earlier
  ones, exactly as in the game. Mods with C# scripts are marked: only their base values from the `.sbc`
  files are shown.
- **Bilingual**: German and English, switchable without restart. Block and component names come from the
  game's or mod's language files.
- **Paths** are detected automatically (all Steam libraries, Proton on Linux) and can be overridden.

## No game files included

Nothing from the game is shipped. Everything is read at runtime from your installation.

## Platforms

- **Linux** (Steam + Proton): tested.
- **Windows**: built in, but **untested**.

## Building

Requirements: Rust (stable), Node.js, on Linux the Tauri dependencies (WebKitGTK 4.1).

```bash
npm install
npx tauri dev          # development
npx tauri build        # installer package
tools/test-all.sh      # all checks
```

## Layout

- `crates/core` – logic without UI (game data, catalog, later blueprints and physics)
- `crates/app` – Tauri application
- `ui/` – user interface (TypeScript, later Three.js for the 3D view)
- `tools/` – check and test scripts
