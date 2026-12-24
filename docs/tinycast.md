# Tinycast

Select Telex text anywhere, press a shortcut, and it becomes Vietnamese in place.

```
Select:  tooi ddang hocj code, fix bug status cho user
Result:  tôi đang học code, fix bug status cho user
```

## Install

The command is one self-contained file, `tinycast/vn-textify.js`. It runs in macOS's own `osascript`, so it needs neither Node nor `npm install`.

1. In Tinycast, open **Settings → Commands** and turn on custom commands.
2. Choose **Import Raycast Scripts** and pick this repository's `tinycast` folder. Tinycast reuses Raycast's script format; Raycast itself isn't involved.
3. Give **Transform Vietnamese Telex** a shortcut, such as `⌘⌥V`.
4. Allow Tinycast in **System Settings → Privacy & Security → Accessibility**. The script needs it to press ⌘C and ⌘V.

Tinycast stores the path to the file, so import it again if you move the repository. After changing the engine, `npm run build` is enough.

Turn on **Show confirmation** in the command's editor to see its outcome: _Transformed_, _Nothing to transform_ or _No text selected_.

The result stays on the clipboard after pasting.

## Tones in the middle of a word

Type the tone key at the end: `ruts` gives rút, and `rust` stays rust. To convert `rust` too, turn on **Tone Keys Anywhere in a Word** in the [input method's menu](input-method.md#settings). Without the input method, this does the same:

```bash
defaults write com.locnguyen1842.inputmethod.VNTextify TonesAnywhere -bool true
```

## Why not a native extension

Tinycast 0.23.0 no longer runs Raycast extensions. Its replacement, native Swift extensions (`.tcext`), only loads in debug builds of Tinycast, and its SDK isn't public yet. A custom command works in the release build today.

## Keep a word in English

The engine knows the common English words that look like Telex. To add one, put it in `ALWAYS_ENGLISH` (or `IN_CONTEXT`, to keep it English only in English lines) in `scripts/build-english-words.mjs`, then run `npm run build:words`. See [How English is detected](architecture.md#how-english-is-detected).

## Try it without a selection

```bash
osascript -l JavaScript tinycast/vn-textify.js "tooi ddang hocj"
```
