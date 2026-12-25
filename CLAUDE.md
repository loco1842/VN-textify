# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

@AGENTS.md

## What this is

Turns Vietnamese typed as plain Telex (`tieengs`) into Vietnamese (tiếng) without mangling the English and code around it. There are two products, each with its own engine:

- **Tinycast command** (JavaScript, `src/`): converts selected text. It ships as one file, `tinycast/vn-textify.js`, run by macOS's `osascript`.
- **Input method** (Rust in `core/`, a thin Swift layer in `macos/`): a macOS input source that converts words as they are typed.

## Commands

Rust needs 1.91 or later. If `cargo` isn't found, run `. ~/.cargo/env` first.

```bash
npm test                        # JavaScript engine, and that the Tinycast bundle is up to date
npm run lint                    # Prettier; `npm run format` fixes
npm run build                   # rebuild tinycast/vn-textify.js after any change in src/
npm run build:words             # rebuild the English word lists (needs network and cargo)

cargo test                      # Rust engine
cargo clippy --all-targets -- -D warnings && cargo fmt --check
macos/build.sh --test           # Swift layer
macos/build.sh                  # build macos/build/VNTextify.app
macos/install.sh                # build, then replace the input method installed on this Mac
```

A single test:

```bash
node --test --test-name-pattern='rust ruts' src/telex.test.js   # cases are named "input → expected"
cargo test --test composer a_backtick                           # one composer test, by name
```

Try something quickly:

```bash
cargo run -- "tooi ddang hocj"                    # finished text
cargo run -- --live "tooi ddang hocj "            # as if typed into the input method
cargo run -- --live --tones-anywhere "rust "      # with the mid-word tone setting on
osascript -l JavaScript tinycast/vn-textify.js "tooi ddang hocj"
```

## Architecture

**The two engines must agree.** `src/telex.js` and `transform` in `core/src/text.rs` implement the same rules for finished text. Change both together, and add cases to `tests/cases.tsv` (default) or `tests/cases-tones-anywhere.tsv` (setting on), which both test suites run. `docs/architecture.md` explains the rules and the reasons behind them.

**Rust layers.** `syllable.rs` holds the closed sets of onsets and rhymes, `decode.rs` turns the keys of one word into letters, and two callers use them:

- `text.rs`: whole lines, where the words on both sides are known.
- `composer.rs`: one key at a time, where only the past is known. It returns an `Update` with text to commit, text still being composed, and whether the app should get the key too.

`Stage` in `decode.rs` is what separates them. `Typing` accepts unfinished syllables, `Typed` lets a later tone key correct an earlier one, and `Text` treats a second tone key as English.

**The composer never changes committed text.** Not every app lets an input method do that. Anything that may still change has to stay in the composing text: words joined by `.`, `-`, `/`, `+` or `:` that may turn out to be an email or path (`held`), an apostrophe, and the space after a word (`has_space`), where Backspace reopens the word and a second space brings back the English word if there is one.

**English words** are handled by rules first, then by lists:

| List | Effect |
|------|--------|
| `ENGLISH` | Always English, so the Vietnamese syllable can't be typed with that spelling |
| `CONTEXT` | Follows the rest of the line. While typing, a second space gives the English word |
| `WHILE_TYPING` | Rust only: words that collide only because a later tone key corrects an earlier one (`cars`) |

Before adding a word to `ENGLISH`, check whether its spelling is the normal way to type a common syllable. `theme` there made thêm impossible to type, so it belongs in `CONTEXT`. Syllables as common as sẽ (`sex`) belong on no list: on `CONTEXT`, mixed lines would lose them.

**Tone keys count at the end of a word:** `ruts` is rút and `rust` is English, unless a mark came first (`tieesng`). The `TonesAnywhere` preference turns this off. The input method's menu sets it, and `src/tinycast.js` reads the same preference.

**The C interface** is written by hand twice, in `core/src/ffi.rs` and `macos/telex.h`. Keep them in step.

## Generated files

Don't edit these by hand:

- `tinycast/vn-textify.js`: from `src/`, by `npm run build`.
- `src/english-words.js` and `core/src/words.rs`: from the lists in `scripts/build-english-words.mjs`, by `npm run build:words`.
