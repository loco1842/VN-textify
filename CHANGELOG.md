# Changelog

## Unreleased

- The engine is also written in Rust, with the same results as the JavaScript one.
- An early macOS input method converts words while you type them. Its icon is a plain V that follows the light or dark menu bar.
- Fixed a crash in the Tinycast command on words such as `quts`.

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
