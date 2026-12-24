# VN Textify

Stop fighting your keyboard. Type freely, transform instantly.

If you type in both Vietnamese and English, you know the struggle: switching keyboards all day, or getting `ủe` when you meant `user`. This project turns Telex into Vietnamese and leaves the English and code around it alone.

[![Telex turning into Vietnamese as it is typed, while meeting, an email address and theme stay as they are](assets/demo.webp)](assets/demo.mp4?raw=true)

_The input method in 40 seconds, in Vietnamese. Click it to download the video with sound._

```
Input:  tooi ddang hocj code, fix bug status cho user
Output: tôi đang học code, fix bug status cho user
```

There are two ways to use it on macOS:

| | Input method (early version) | Tinycast command |
|---|---|---|
| Converts | Words as you type them | Text you select, with a shortcut |
| Best for | Typing Vietnamese all day | Staying in your English keyboard |
| Needs | macOS 13 or later, [Rust](https://rustup.rs) 1.91 or later and Xcode's command line tools | [Tinycast](docs/tinycast.md) |

## Quick start

Clone this repository, then set up either one.

### Input method

```bash
macos/install.sh
```

Then turn on **VN Textify** in **System Settings → Keyboard → Text Input → Edit… → + → Vietnamese**. [Details](docs/input-method.md).

### Tinycast command

1. In Tinycast, open **Settings → Commands → Import Raycast Scripts** and pick the `tinycast` folder.
2. Give **Transform Vietnamese Telex** a shortcut, such as `⌘⌥V`.

Select Telex text and press the shortcut to convert it in place. [Details](docs/tinycast.md).

## Features

- **Leaves English alone.** Words that aren't Vietnamese syllables stay as they are (`status`, `user`, `data`), and so do English words that happen to look like Telex (`bus`, `room`).
- **Leaves code alone.** URLs, emails, paths, file names and `snake_case` pass through.
- **Tones at the end of a word.** `ruts` gives rút, and `rust` stays rust. If you type `rust` for rút, [a setting](docs/input-method.md#settings) allows it.
- **Punctuation-aware.** `tanf,` → `tàn,` and `vaf/hoawcj` → `và/hoặc`.
- **Private.** No network, no tracking and no dependencies.
- **Reusable engine.** `src/telex.js` runs anywhere: Electron, Tauri, a browser extension or the command line.

### Words in both languages

Some words are common in both languages, such as `car` (cả), `six` (sĩ) and `theme` (thêm). They stay English in an English line and become Vietnamese otherwise. In the input method, press Space twice to get the English word back:

| You type | You get |
|---|---|
| `ddooir theme nhes` | đổi thêm nhé |
| `ddooir theme␣␣nhes` | đổi theme nhé |

The Tinycast command has no such shortcut, so a single English one in a Vietnamese sentence is converted.

## Docs

| Document | Content |
|----------|---------|
| [Input method](docs/input-method.md) | Vietnamese as you type, as a macOS input source |
| [Tinycast](docs/tinycast.md) | Installation, permissions, adding English words |
| [Architecture & Engine](docs/architecture.md) | Syllables, English detection, tone placement |
| [Integration Guide](docs/integration.md) | API, Electron, Tauri, browser extension, CLI examples |

## Development

```bash
npm install
npm test
npm run build          # after changing src/
npm run build:words    # after changing the English word lists
cargo test             # the Rust engine, used by the input method
macos/build.sh --test  # the macOS part of the input method
```

The JavaScript and Rust engines follow the same rules and share the cases in `tests/`, so change both together.

## License

MIT

The English word list is derived from [FrequencyWords](https://github.com/hermitdave/FrequencyWords), CC BY-SA 4.0. Words added by hand were chosen with the help of [wordfreq](https://github.com/rspeer/wordfreq), Wikipedia and [NLLB](https://opus.nlpl.eu/NLLB) frequencies.
