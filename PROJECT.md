Project Name: Vietnamese Telex Transformer
Category: Productivity / Text Manipulation Tool

Problem: Standard Vietnamese IMEs (Telex/VNI) interfere with coding, terminal commands, and English-Vietnamese mixed typing. Manual keyboard switching breaks developer flow.

Solution: Post-processing transformation tool. Select text → press hotkey → text is parsed for Telex marks and replaced with Unicode-compliant Vietnamese. The engine auto-detects English words via full syllable structure validation.

Tech Stack:
- Platform: Tinycast custom command (macOS), run by `osascript`
- Language: JavaScript, no dependencies
- Input method for macOS: Rust engine (`core/`) with a thin Swift layer (`macos/`)

See `docs/architecture.md` for the engine, `docs/tinycast.md` for the command and `docs/input-method.md` for the input method.
