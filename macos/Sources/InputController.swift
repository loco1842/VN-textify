import InputMethodKit

/// One per text field that has the keyboard. Info.plist names it, so the name must stay.
@objc(InputController)
final class InputController: IMKInputController {
    private let composition = Composition()

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask([.keyDown, .leftMouseDown]).rawValue)
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event, let client = sender as? IMKTextInput else { return false }
        return composition.handle(event, into: Client(input: client))
    }

    override func commitComposition(_ sender: Any!) {
        guard let client = sender as? IMKTextInput else { return }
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
