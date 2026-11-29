# Aura MD

A minimalist Markdown editor built with Tauri v2, Svelte 5, and TypeScript.

## Features

- Live WYSIWYG + raw split editing with bidirectional sync
- Multi-tab document management with session persistence
- Clean, export-grade live preview (no raw markdown symbols)
- Five curated themes (Obsidian Noir, Tokyo Night, Catppuccin Mocha, Nord, Editorial Paper) plus custom themes
- Extensions & themes marketplace with 1-click installs
- Distraction-free Zen Mode, collapsible sidebar, command palette
- Export to PDF, HTML, DOCX, EPUB, and presentation slides
- Auto-updates via signed releases

## Development

```powershell
cd C:\Users\cris\OpenBot\Shared\aura-md
npm.cmd run tauri dev
```

## Build

```powershell
npm.cmd run tauri build
```

The `.exe` and signed installer are produced under `src-tauri/target/release/`.

## Checks

```powershell
npm.cmd run check
npm.cmd run build
```

Backend tests:

```powershell
cd src-tauri
cargo test
```
