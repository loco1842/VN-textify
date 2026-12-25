# Input method

VN Textify can also be a macOS input source: words turn into Vietnamese as you type them.

It is an early version. The logic is tested, but it has not been tried across many apps yet.

## Install

You need macOS 13 or later, [Rust](https://rustup.rs) 1.91 or later and Xcode's command line tools.

```bash
macos/install.sh
```

The script builds the app, copies it to `~/Library/Input Methods` and registers it. Then turn it on in **System Settings → Keyboard → Text Input → Edit… → + → Vietnamese → VN Textify**. If it isn't listed, quit System Settings and reopen it. If that doesn't help, log out and back in.

Switch between it and your English keyboard as usual, with the menu, Control-Space or the Globe key. It needs no Accessibility permission. Run the script again to update.

## Typing

- **Any key order.** `tieengs`, `tieesng` and `tienges` all give tiếng.
- **Tones go at the end.** `ruts` gives rút, and `rust` stays rust: in the middle of a word, `s`, `f`, `r`, `x` and `j` are ordinary letters. The exception is a word that already has a mark, which can't be English: `tieesng` still gives tiếng.
- **Fixing a tone.** Type another tone key to change it (`as` then `f` gives à), or `z` to remove it.
- **Backspace** deletes the last letter you see, with its marks. Right after a space it takes the space back and the word goes on: `gi`, space, Backspace, `f` gives gì.
- **English comes back by itself.** When a word ends and isn't Vietnamese, the keys you typed return: `book`, `status`, `hero`.
- **Escape** returns the word you are typing to its keys: `sẽ` goes back to `sex`. The rest of that word then stays as typed. After `cais-` or `cais-dat` it returns `cais`.
- **Words English also uses**, such as `theme` (thêm) and `mono` (môn), become Vietnamese unless the line so far is mostly English. Press Space twice to get the English word back: `theme` and two spaces give `theme` and one space.
- **URLs, emails, paths, file names and identifiers** are left alone. A word followed by `.`, `-`, `/`, `+` or `:` waits for what comes next, so `hoaf.nguyen@…` shows `hòa.` for a moment, then takes its mark back. A single slash still counts as "or", so `vaf/hoawcj` gives và/hoặc.
- **In Telegram for macOS**, a word shows as it would be sent if you pressed Return now, so `vieet` only turns into việt when you type the `j`. Other apps show viêt at once. Telegram breaks the line instead of sending while an input method is composing a word, so there the word has to be ordinary text.
- **Names with an apostrophe** such as `O'Hara` stay as typed.

Words common in both languages (`six`, `car`) stay English when the line so far is mostly English. An input method can't see the words that come next, so it guesses wrong more often than [converting finished text](tinycast.md).

## Settings

Do you type `rust` for rút? With VN Textify selected, open the keyboard menu in the menu bar and turn on **Tone Keys Anywhere in a Word**. Both `rust` and `ruts` then give rút. More English words look like Vietnamese this way, so it is off at first. The [Tinycast command](tinycast.md) follows the same setting.

## Not there yet

- VNI, and shortcuts such as `vn` → Việt Nam.
- `w` on its own for ư: type `uw`.
- Changing a word once you have typed anything but a space after it.
- Windows and Linux. The engine is portable, but only macOS has an app.

## How it is built

| Part | Role |
|------|------|
| `core/` | The engine in Rust, with no dependencies |
| `core/src/composer.rs` | Composes one word from the keys, and settles it when it ends |
| `core/src/ffi.rs`, `macos/telex.h` | The C interface between Rust and Swift |
| `macos/Sources/Composition.swift` | Turns key events into composer calls |
| `macos/Sources/InputController.swift` | Connects that to InputMethodKit |

```bash
cargo test             # the engine
macos/build.sh --test  # the macOS part
```

The Rust engine also converts finished text, by the same rules as the JavaScript one. Both run the cases in `tests/cases.tsv`, and in `tests/cases-tones-anywhere.tsv` with that setting on. For a quick try:

```bash
cargo run -- "tooi ddang hocj"         # finished text
cargo run -- --live "tooi ddang hocj"  # as if typed
```
