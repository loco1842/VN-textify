import InputMethodKit

/// One per text field that has the keyboard. Info.plist names it, so the name must stay.
@objc(InputController)
final class InputController: IMKInputController {
    /// The Tinycast command reads this setting too, in src/tinycast.js.
    private static let tonesAnywhereKey = "TonesAnywhere"
    private let composition = Composition()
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
        return composition.handle(event, into: Client(input: client))
    }

    override func commitComposition(_ sender: Any!) {
        guard let client = sender as? IMKTextInput ?? self.client() else { return composition.discard() }
        composition.leave(Client(input: client))
    }

    override func deactivateServer(_ sender: Any!) {
        commitComposition(sender)
        super.deactivateServer(sender)
    }
}

private struct Client: TextTarget {
    static let nowhere = NSRange(location: NSNotFound, length: NSNotFound)
    let input: IMKTextInput

    func insert(_ text: String) {
        input.insertText(text, replacementRange: Self.nowhere)
    }

    func showComposing(_ text: String) {
        // Asks for no underline. Apps are free to draw one anyway.
        let marked = NSAttributedString(string: text, attributes: [.underlineStyle: 0])
        input.setMarkedText(
            marked, selectionRange: NSRange(location: marked.length, length: 0), replacementRange: Self.nowhere)
    }
}
