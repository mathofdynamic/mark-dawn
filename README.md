![mark-dawn banner](banner.png)

# mark-dawn

A calm Markdown reader and editor that treats Persian and English as equals. Files open ready to read; one key switches to writing.

## What it does

- **Read, Edit, Split.** `Ctrl+E` switches between reading and editing at the same place in the text. `Ctrl+\` shows both.
- **Write in the formatted page.** Markdown symbols appear only on the line you are editing. Select text for a format bar, paste or drop pictures.
- **Mixed Persian and English.** Every paragraph, list, table cell and editor line gets its own direction. Vazirmatn is built in, so text looks the same on every computer.
- **Persian clean-up.** Corrects ي and ك, half-spaces, punctuation and digits, and shows every change first.
- **Live refresh.** The page follows when another program changes the file.
- **Your work is safe.** Unsaved tabs come back after a crash or restart, saves are atomic, and a file changed by another program is never overwritten without asking.
- **Old files open correctly.** UTF-8, UTF-16 and Windows-1256 are detected and kept.
- Focus mode (`F11`), tabs, folder and outline sidebar, find while reading, replace, clickable task lists, HTML export, print to PDF.
- **At home on Windows 11.** Mica backdrop, your accent colour, tabs in the title bar and snap layouts. Dawn and Paper looks are there too.
- Smooth motion, frosted glass, and about 30 settings in one searchable place. English and Persian interface.

| Shortcut | Action |
| --- | --- |
| `Ctrl+E` / `Ctrl+\` | Read or edit / split view |
| `Ctrl+P` | Find any command, file or heading |
| `Ctrl+F` / `Ctrl+H` | Find / replace |
| `Ctrl+B` `Ctrl+I` `Ctrl+K` | Bold, italic, link |
| `Ctrl+1` to `Ctrl+4` | Heading level |
| `Ctrl+.` | Fit the page to the window |
| `Ctrl+Shift+E` | Sidebar |
| `Ctrl+Shift+T` | Reopen a closed tab |
| `Shift+Space` | Persian half-space |
| `Ctrl+,` | Settings |

## Updating

Run the new installer over the version you have. It replaces mark-dawn 1.0 and 2.x (Windows asks for permission once), brings over the language, theme and recent files, and keeps `.md` files opening in mark-dawn. An installed 3.x updates without questions.

## Development

```sh
npm install
npm run dev          # the interface in a browser, with sample files
npm test             # Markdown, direction, search and formatting tests
npm run tauri dev    # the desktop app (needs Rust)
npm run tauri build  # the Windows installer
cargo test --manifest-path src-tauri/core/Cargo.toml   # file handling tests
```

| Path | Contents |
| --- | --- |
| `src/lib` | Direction, Markdown, search and formatting. No UI code |
| `src/ui` | Interface components |
| `src/state.ts` | Open documents, saving, sessions |
| `src/platform.ts` | The only code that talks to the computer or the browser |
| `src-tauri/core` | File access, encodings and atomic saves |

The interface uses Preact and CodeMirror 6 inside a Tauri 2 window.
