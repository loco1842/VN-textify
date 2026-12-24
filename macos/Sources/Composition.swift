import AppKit

/// Where composed text goes. The real one is the app being typed into.
protocol TextTarget {
    func insert(_ text: String)
    func showComposing(_ text: String)
}

/// Turns key events into calls to the Rust composer, and its answers into text.
final class Composition {
    private let composer = telex_composer_new()!
    private var isComposing = false

    deinit { telex_composer_free(composer) }

    /// Whether a tone key also counts in the middle of a word ("rust" for rút).
    var allowsTonesAnywhere = false {
        didSet { telex_composer_set_tones_anywhere(composer, allowsTonesAnywhere) }
    }

    /// Returns whether the event is used up. When it isn't, the app gets it too.
    func handle(_ event: NSEvent, into target: TextTarget) -> Bool {
        if event.type == .flagsChanged {
            // Apps take shortcuts such as Command-A before the input method sees the letter, but
            // Command itself still gets here.
            if event.modifierFlags.contains(.command) { leave(target) }
            return false
        }
        guard event.type == .keyDown else {
            leave(target)
            return false
        }
        let isShortcut = !event.modifierFlags.isDisjoint(with: [.command, .control])
        let isPlain = event.modifierFlags.isDisjoint(with: [.command, .control, .option])
        guard !isShortcut, let character = event.characters?.unicodeScalars.first,
            event.characters?.unicodeScalars.count == 1
        else {
            leave(target)
            return false
        }
        switch character.value {
        case 0x7F where isPlain:
            return apply(telex_composer_backspace(composer), to: target)
        case 0x1B:
            return apply(telex_composer_restore(composer), to: target)
        case 0x7F, 0xF700...0xF8FF:
            // Arrows, Home, Forward Delete and the like move the cursor somewhere unknown.
            leave(target)
            return false
        default:
            return apply(telex_composer_type(composer, character.value), to: target)
        }
    }

    /// Finishes the word and forgets the line, because the cursor is about to be elsewhere.
    func leave(_ target: TextTarget) {
        _ = apply(telex_composer_leave(composer), to: target)
    }

    /// Forgets everything without inserting it, for when there is nowhere to insert it.
    func discard() {
        _ = telex_composer_leave(composer)
        isComposing = false
    }

    private func apply(_ update: TelexUpdate, to target: TextTarget) -> Bool {
        let commit = String(update.commit)
        let composing = String(update.composing)
        if !commit.isEmpty { target.insert(commit) }
        // An empty composition still has to be shown once, to remove the last letter.
        if !composing.isEmpty || (isComposing && commit.isEmpty) { target.showComposing(composing) }
        isComposing = !composing.isEmpty
        return update.handled
    }
}

extension String {
    fileprivate init(_ text: TelexText) {
        self.init(decoding: UnsafeBufferPointer(start: text.bytes, count: text.length), as: UTF8.self)
    }
}
