![mark-dawn banner](banner.png)

# mark-dawn

mark-dawn is a small desktop app for writing and reading Markdown. The current app is a native Rust rewrite with a split editor and live preview.

## Features

- Live Markdown preview with headings, links, lists, tables, quotes, code, and images
- Write, Split, and Read views with a resizable divider in Split
- Settings (`Ctrl+,`) for interface language and font, theme contrast, popup opacity and blur, and editor preferences
- 19 preset palettes, a system theme, and a custom theme with editable colors
- English and Persian interface options, plus right-to-left document editing and preview
- SOLO mode for editing plain paragraphs, headings, and list items in the rendered document
- New, open, save, save as, drag and drop, and opening a file from the command line
- Formatting toolbar, Find & Replace, document outline, command palette, and linked scrolling
- Markdown table insertion and spreadsheet paste, smart lists, footnotes, table of contents, and HTML export
- System font selection and adjustable text size
- Optional `.md` and `.markdown` file association on Windows

## Run and build

Install the stable Rust toolchain, then run the app from the repository root:

```sh
cargo run
```

Open a Markdown file on launch:

```sh
cargo run -- path/to/document.md
```

Build an optimized binary:

```sh
cargo build --release
```

On Windows, the executable is `target/release/mark-dawn.exe`.

## Windows installer and updates

Build the installable setup file with:

```powershell
powershell -ExecutionPolicy Bypass -File .\packaging\build-installer.ps1
```

The versioned installer is written to `artifacts/windows/mark-dawn-Setup-<version>.exe`. It upgrades the existing mark-dawn installation in its current folder, including the earlier Electron install, and creates Start menu and desktop shortcuts. It leaves user documents and settings outside the install folder untouched. For each release, bump the version in `Cargo.toml`, run the same command, and distribute the new setup file. The installer identity and upgrade location stay stable across releases.

## Tech stack

| Layer | Technology |
| --- | --- |
| Language | Rust |
| Desktop UI | eframe and egui |
| Markdown parser | pulldown-cmark |
| File dialogs | rfd |

The repository also retains the earlier Electron and React implementation and its packaged build under `electron/`, `src/*.tsx`, and `dist/` for reference and local comparison. Cargo is the build and launch path for the current app.

## License

MIT
