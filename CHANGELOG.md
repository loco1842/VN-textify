# Changelog

## Unreleased

- The engine is also written in Rust, with the same results as the JavaScript one.
- An early macOS input method converts words while you type them. Its icon is a plain V that follows the light or dark menu bar.
- A tone key now counts only at the end of a word: `ruts` gives rút, and `rust`, `test` and `last` stay English. The input method's menu has a setting to accept it anywhere, which the Tinycast command follows too.
- `theme`, `mono`, `caps`, `low`, `mix` and about 20 more can be typed as thêm, môn, cáp, lơ and mĩ again. They stay English in English lines.
- In the input method, `cor` corrected with `s` gives có instead of `cors`.
- In the input method, a second space brings such a word back in English: `theme` and a space give thêm, and another space gives `theme`.
- In the input method, Vietnamese can be typed after a backtick.
- In the input method, fixing a typo in an English word (`soom` to `soon`) no longer turns it into Vietnamese.
- In the input method, words that were deleted or restored with Escape, and words such as `do` and `can` that Vietnamese uses too, no longer make the rest of the line English.
- In the input method, Return sends the message in Telegram for macOS while a word is being composed, instead of breaking the line. A word there shows as it would be sent.
- Backspace in the input method deletes from the word being typed. Before, it ended the word, so `soom` could not be corrected to `soon`.
- In the input method, deleting the space after a word lets you go on with it: `gi`, space, Backspace, `f` gives gì instead of `gif`.
- Backspace in the input method keeps the marks on what is left: hát becomes há, not `has`.
- `ngoawpj` gives ngoặp, and paths such as `src/max` stay as typed.
- Fixed a crash in the Tinycast command on words such as `quts`.
- File names with a number before the extension (`hoaf-1990.jpg`) and many more tech terms and names (`nginx`, `exe`, `pojo`, `oreo`) stay as typed.

## 2.0.0

- Tinycast replaces Raycast. The command is a single script with no dependencies.
- English words that look like Telex stay English by default: `hero`, `test`, `room`, `if`.
- Words common in both languages (`last`, `car`, `max`) follow the language of their line.
- Contractions, URLs, emails, paths and file names are left alone.
- Fixed tone placement: `quyeets` → quyết, `yeens` → yến, `khuyur` → khuỷu.
- Fixed `w`: `thuowr` → thuở, `quowr` → quở, `ruouwj` → rượu, `huuwf` → hừu, `giuawx` → giữa.
- `uy` now follows the same traditional style as `oa` and `oe`: thủy, not thuỷ.
- Words joined by punctuation are transformed: `vaf/hoawcj` → và/hoặc.

## 1.0.0

- Initial version, for Raycast.
