import AppKit
import Carbon.HIToolbox

/// Where composed text goes. The real one is the app being typed into.
protocol TextTarget {
    func insert(_ text: String)
    func showComposing(_ text: String)
    /// Whether composing text is ordinary text to the app, which may take it at any key.
    var isInPlace: Bool { get }
    /// Returns false, and forgets the composing text, if the app has changed it or moved the cursor.
    func checkComposing() -> Bool
}

extension TextTarget {
    var isInPlace: Bool { false }
    func checkComposing() -> Bool { true }
}

/// A text field that can be read and changed anywhere.
protocol EditableText {
    func selectedRange() -> NSRange
    func text(in range: NSRange) -> String?
    func replace(_ range: NSRange, with text: String)
}

/// Keeps the composing text as ordinary text in the field and replaces it at every key.
///
/// Telegram passes Return to the input method while there is marked text, and then breaks the line
/// instead of sending. Without marked text it sends, but the input method never sees the key.
final class InPlaceText: TextTarget {
    private let field: EditableText
    private var composing = ""
    let isInPlace = true

    init(field: EditableText) { self.field = field }

    func insert(_ text: String) {
        showComposing(text)
        composing = ""
    }

    func showComposing(_ text: String) {
        guard text != composing else { return }
        // Text that is gone must not come back at the cursor.
        if let range = composing.isEmpty ? field.selectedRange() : composingRange { field.replace(range, with: text) }
        composing = text
    }

    func checkComposing() -> Bool {
        let isIntact =
            composing.isEmpty ? !isAtLineStart : composingRange.flatMap(field.text(in:)) == composing
        if !isIntact { composing = "" }
        return isIntact
    }

    /// Whether there is no line to remember: the message was sent, or Shift-Return broke the line.
    private var isAtLineStart: Bool {
        let location = field.selectedRange().location
        guard location != NSNotFound, location > 0 else { return location == 0 }
        return field.text(in: NSRange(location: location - 1, length: 1))?.last?.isNewline == true
    }

    /// Where the composing text is if nothing has changed: right before the cursor.
    private var composingRange: NSRange? {
        let selection = field.selectedRange()
        let length = composing.utf16.count
        guard selection.location != NSNotFound, selection.length == 0, selection.location >= length else { return nil }
        return NSRange(location: selection.location - length, length: length)
    }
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

    private var showsFinal = false {
        didSet { telex_composer_set_shows_final(composer, showsFinal) }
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
        if showsFinal != target.isInPlace { showsFinal = target.isInPlace }
        if !target.checkComposing() { discard() }
        let isShortcut = !event.modifierFlags.isDisjoint(with: [.command, .control])
        let isPlain = event.modifierFlags.isDisjoint(with: [.command, .control, .option])
        guard !isShortcut, let character = event.characters?.unicodeScalars.first,
            event.characters?.unicodeScalars.count == 1
        else {
            leave(target)
            return false
        }
        // Input methods get U+0008 for Backspace and U+007F for Forward Delete, unlike apps.
        if event.keyCode == kVK_Delete, isPlain {
            return apply(telex_composer_backspace(composer), to: target)
        }
        if event.keyCode == kVK_Delete || event.keyCode == kVK_ForwardDelete {
            leave(target)
            return false
        }
        switch character.value {
        case 0x1B:
            return apply(telex_composer_restore(composer), to: target)
        case 0xF700...0xF8FF:
            // Arrows, Home and the like move the cursor somewhere unknown.
            leave(target)
            return false
        default:
            return apply(telex_composer_type(composer, character.value), to: target)
        }
    }

    /// Finishes the word and forgets the line, because the cursor is about to be elsewhere.
    func leave(_ target: TextTarget) {
        guard target.checkComposing() else { return discard() }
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
