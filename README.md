# Vietnamese Telex Transformer

Stop fighting your keyboard. Type freely, transform instantly.

If you type in both Vietnamese and English, you know the struggle — constant IME switching, accidental transforms in English text (`catcher` → `cảtche`, `user` → `ủe`), and mental overhead. This extension lets you stay in your English keyboard and transform selected Telex text into proper Vietnamese with one hotkey.

```
Input:  tooi ddang hocj code, fix bug status cho user
Output: tôi đang học code, fix bug status cho user
```

## Features

- **Free-flow typing.** No keystroke interception. Type Telex in any language mode.
- **Leaves English alone.** Words that aren't Vietnamese syllables stay as they are (`status`, `user`, `data`), and so do English words that happen to look like Telex (`hero`, `test`, `room`).
- **Leaves code alone.** URLs, emails, paths, file names and `snake_case` pass through.
- **Punctuation-aware.** `tanf,` → `tàn,` and `vaf/hoawcj` → `và/hoặc`.
- **Zero dependencies.** Pure JavaScript, no network, no tracking.
- **Reusable engine.** `telex.js` runs anywhere — Electron, Tauri, browser extension, CLI.

## Quick Start (Tinycast)

1. Clone this repository.
2. In Tinycast, open **Settings → Commands → Import Raycast Scripts** and pick the `tinycast` folder.
3. Give **Transform Vietnamese Telex** a shortcut, such as `⌘⌥V`.

Select Telex text → press the shortcut → transformed in place. [Details](docs/tinycast.md).

To get Vietnamese while you type instead, install the [input method](docs/input-method.md) (early version).

## Docs

| Document | Content |
|----------|---------|
| [Input method](docs/input-method.md) | Vietnamese as you type, as a macOS input source |
| [Tinycast](docs/tinycast.md) | Installation, permissions, adding English words |
| [Architecture & Engine](docs/architecture.md) | Syllables, English detection, tone placement |
| [Integration Guide](docs/integration.md) | API, Electron, Tauri, browser extension, CLI examples |

## Known Limitations

Some words are common in both languages, such as `car` (cả), `last` (lát) and `max` (mã). They stay English in an English line and become Vietnamese in a Vietnamese one, so a single English one inside a Vietnamese sentence is converted.

## Development

```bash
npm install
npm test
npm run build        # after changing src/
npm run build:words  # after changing the English word lists
cargo test           # the Rust engine, used by the input method
```

## License

MIT

The English word list is derived from [FrequencyWords](https://github.com/hermitdave/FrequencyWords), CC BY-SA 4.0.
