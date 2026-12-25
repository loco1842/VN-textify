import InputMethodKit

/// One per text field that has the keyboard. Info.plist names it, so the name must stay.
@objc(InputController)
final class InputController: IMKInputController {
    /// The Tinycast command reads this setting too, in src/tinycast.js.
    private static let tonesAnywhereKey = "TonesAnywhere"
    /// Apps that take Return for a line break while a word is being composed.
    private static let inPlaceApps = ["ru.keepcoder.Telegram"]
    private let composition = Composition()
    private var inPlaceText: InPlaceText?
    private var allowsTonesAnywhere: Bool { UserDefaults.standard.bool(forKey: Self.tonesAnywhereKey) }

    /// The settings, which macOS shows in the keyboard menu below the input sources.
    override func menu() -> NSMenu! {
        let item = NSMenuItem(
            title: "Tone Keys Anywhere in a Word (rust → rút)", action: #selector(toggleTonesAnywhere(_:)),
            keyEquivalent: "")
        item.target = self
        item.state = allowsTonesAnywhere ? .on : .off
        let menu = NSMenu()
        menu.addItem(item)
        return menu
    }

    @objc private func toggleTonesAnywhere(_ sender: Any?) {
        UserDefaults.standard.set(!allowsTonesAnywhere, forKey: Self.tonesAnywhereKey)
    }

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask([.keyDown, .flagsChanged, .leftMouseDown]).rawValue)
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event, let client = sender as? IMKTextInput else { return false }
        // Every text field has a controller of its own, so each looks up the current setting.
        if composition.allowsTonesAnywhere != allowsTonesAnywhere {
            composition.allowsTonesAnywhere = allowsTonesAnywhere
        }
        return composition.handle(event, into: target(for: client))
    }

    override func commitComposition(_ sender: Any!) {
        guard let client = sender as? IMKTextInput ?? self.client() else { return composition.discard() }
        composition.leave(target(for: client))
    }

    private func target(for client: IMKTextInput) -> TextTarget {
        // It remembers the composing text, so it has to last as long as the composition.
        if let inPlaceText { return inPlaceText }
        guard Self.inPlaceApps.contains(client.bundleIdentifier() ?? "") else { return Client(input: client) }
        let target = InPlaceText(field: Client(input: client))
        inPlaceText = target
        return target
    }

    override func deactivateServer(_ sender: Any!) {
        commitComposition(sender)
        super.deactivateServer(sender)
    }
}

private struct Client: TextTarget, EditableText {
    static let nowhere = NSRange(location: NSNotFound, length: NSNotFound)
    let input: IMKTextInput

    func insert(_ text: String) {
        input.insertText(text, replacementRange: Self.nowhere)
    }

    func selectedRange() -> NSRange { input.selectedRange() }

    func text(in range: NSRange) -> String? { input.attributedSubstring(from: range)?.string }

    func replace(_ range: NSRange, with text: String) {
        input.insertText(text, replacementRange: range)
    }

    func showComposing(_ text: String) {
        // Asks for no underline. Apps are free to draw one anyway.
        let marked = NSAttributedString(string: text, attributes: [.underlineStyle: 0])
        input.setMarkedText(
            marked, selectionRange: NSRange(location: marked.length, length: 0), replacementRange: Self.nowhere)
    }
}
