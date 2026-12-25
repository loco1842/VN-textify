import AppKit

/// Behaves like a text field: composing text sits at the end until it is replaced or committed.
final class Field: TextTarget {
    var text = ""
    var composing = ""
    func insert(_ new: String) { text += new; composing = "" }
    func showComposing(_ new: String) { composing = new }
}

func key(_ characters: String, _ modifiers: NSEvent.ModifierFlags = [], code: UInt16 = 0) -> NSEvent {
    NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: modifiers, timestamp: 0, windowNumber: 0, context: nil,
        characters: characters, charactersIgnoringModifiers: characters, isARepeat: false, keyCode: code)!
}

func click() -> NSEvent {
    NSEvent.mouseEvent(
        with: .leftMouseDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0, context: nil,
        eventNumber: 0, clickCount: 1, pressure: 1)!
}

/// Sends the events, letting the field act on the keys the input method passes on.
func send(_ events: [NSEvent], to field: Field = Field(), with composition: Composition = Composition()) -> Field {
    for event in events where !composition.handle(event, into: field) && event.type == .keyDown {
        guard event.modifierFlags.isDisjoint(with: [.command, .control]) else { continue }
        switch event.characters! {
        case "\u{8}": if !field.text.isEmpty { field.text.removeLast() }
        case "\u{1B}", "\u{F702}", "\u{7F}": break
        default: field.text += event.characters!
        }
    }
    return field
}

func keys(_ text: String) -> [NSEvent] { text.map { key(String($0)) } }

var failures = 0
func expect(_ field: Field, _ text: String, composing: String = "", line: Int = #line) {
    guard field.text != text || field.composing != composing else { return }
    failures += 1
    print("line \(line): got “\(field.text)|\(field.composing)”, expected “\(text)|\(composing)”")
}

// The characters that macOS gives an input method, which aren't those that apps get.
let delete = key("\u{8}", code: 51), forwardDelete = key("\u{7F}", code: 117), escape = key("\u{1B}"), left = key("\u{F702}")

expect(send(keys("tooi ddang hocj")), "tôi đang ", composing: "học")
expect(send(keys("tooi ddang hocj code, hero.\r")), "tôi đang học code, hero.\r")
expect(send(keys("tieengs") + [delete]), "", composing: "tiến")
expect(send(keys("a") + [delete]), "", composing: "")
expect(send(keys("tieengs") + [forwardDelete]), "tiếng")
expect(send(keys("tieengs") + [key("\u{8}", .option, code: 51)]), "tiến")
expect(send(keys("cais ") + [delete, delete]), "", composing: "cá")
expect(send(keys("sex") + [escape]), "sex")
expect(send(keys("cais") + [left] + keys("x")), "cái", composing: "x")
expect(send(keys("cais") + [click()] + keys("x")), "cái", composing: "x")
expect(send(keys("cais") + [key("s", .command)]), "cái")
expect(send([key("™", .option)] + keys("cais ")), "™", composing: "cái ")
expect(send(keys("Max's cais ")), "Max's ", composing: "cái ")
expect(send(keys("hoaf.")), "", composing: "hòa.")
expect(send(keys("hoaf.nguyen@x.vn cais-")), "hoaf.nguyen@x.vn ", composing: "cái-")
expect(send(keys("xong rooif.\r")), "xong rồi.\r")
expect(send(keys("mas") + [escape] + keys("ter ")), "master ")
expect(send(keys("'taast car' ")), "'tất cả' ")
expect(send(keys("a@b.vn") + [key("\u{3}")] + keys("cais ")), "a@b.vn\u{3}", composing: "cái ")
// A click leaves the URL behind, so the next word isn't taken for part of it.
expect(send(keys("https://a.b/c") + [click()] + keys("cais ")), "https://a.b/c", composing: "cái ")

expect(send(keys("cais-dat") + [escape]), "cais-dat")

func modifier(_ flags: NSEvent.ModifierFlags) -> NSEvent {
    NSEvent.keyEvent(
        with: .flagsChanged, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0, context: nil,
        characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: 55)!
}
// The app takes the letter of a shortcut, so only the Command key shows that one was used.
expect(send(keys("https://a.b/c") + [modifier(.command), modifier([])] + keys("cais ")), "https://a.b/c", composing: "cái ")
expect(send(keys("cais") + [modifier(.command)]), "cái")
expect(send(keys("cais") + [modifier(.shift), modifier([])]), "", composing: "cái")

let abandoned = Composition()
_ = send(keys("a@b.vn cais"), with: abandoned)
abandoned.discard()
expect(send(keys("banj "), with: abandoned), "", composing: "bạn ")

expect(send(keys("rust ruts ")), "rust ", composing: "rút ")
expect(send(keys("theme ")), "", composing: "thêm ")
expect(send(keys("theme  nhes ")), "theme ", composing: "nhé ")
expect(send(keys("theme nuwax\r")), "thêm nữa\r")
expect(send(keys("theme \r")), "thêm \r")
expect(send(keys("theme ") + [click()] + keys("x")), "thêm ", composing: "x")
let anywhere = Composition()
anywhere.allowsTonesAnywhere = true
expect(send(keys("rust ") + [click()] + keys("rust "), with: anywhere), "rút ", composing: "rút ")
expect(send(keys("gi ") + [delete] + keys("f")), "", composing: "gì")
expect(send(keys("gi ") + [click()]), "gi ")
expect(send(keys("gi \r")), "gi \r")

/// Behaves like Telegram's message field: Return sends the message and Shift-Return breaks the line,
/// both without telling the input method, unless there is marked text.
final class MessageField: EditableText {
    let view = NSTextView()
    lazy var target = InPlaceText(field: self)
    var sent: [String] = []
    func selectedRange() -> NSRange { view.selectedRange() }
    func text(in range: NSRange) -> String? {
        view.attributedSubstring(forProposedRange: range, actualRange: nil)?.string
    }
    func replace(_ range: NSRange, with text: String) { view.insertText(text, replacementRange: range) }

    func send(_ events: [NSEvent], with composition: Composition = Composition()) -> Self {
        for event in events {
            let isReturn = event.type == .keyDown && event.characters == "\r" && !view.hasMarkedText()
            if isReturn, event.modifierFlags.contains(.shift) {
                view.insertNewline(nil)
            } else if isReturn {
                sent.append(view.string)
                view.string = ""
            } else if !composition.handle(event, into: target), event.type == .keyDown {
                switch event.characters! {
                case "\u{8}": view.deleteBackward(nil)
                case "\u{1B}": break
                case "\u{F702}": view.moveLeft(nil)
                default: view.insertText(event.characters!, replacementRange: view.selectedRange())
                }
            }
        }
        return self
    }
}

func expectSent(_ events: [NSEvent], _ sent: [String], left: String = "", line: Int = #line) {
    let field = MessageField().send(events)
    guard field.sent != sent || field.view.string != left else { return }
    failures += 1
    print("line \(line): sent \(field.sent), left “\(field.view.string)”, expected \(sent), “\(left)”")
}

expectSent(keys("chaof banj\r"), ["chào bạn"])
expectSent(keys("very good\r"), ["very good"])
expectSent(keys("chaof\rchaof banj\rbook\r"), ["chào", "chào bạn", "book"])
expectSent(keys("hoaf.nguyen@x.vn\r"), ["hoaf.nguyen@x.vn"])
expectSent(keys("theme \rtheme  nhes\r"), ["thêm ", "theme nhé"])
// What was sent says nothing about the next message.
expectSent(keys("hello!\rcar nhaf\r"), ["hello!", "cả nhà"])
expectSent(keys("tieengs") + [delete], [], left: "tiến")
expectSent(keys("a") + [delete], [])
expectSent(keys("see") + [delete], [], left: "se")
expectSent(keys("cais ") + [delete, delete], [], left: "cá")
expectSent(keys("cais") + [left] + keys("x"), [], left: "cáxi")
expectSent(keys("gi ") + [delete] + keys("f\r"), ["gì"])
expectSent(keys("muoons") + [delete], [], left: "muố")
expectSent(keys("muoons") + [delete] + keys("n\r"), ["muốn"])
// A line break the input method never saw still starts a new line.
let lineBreak = key("\r", .shift)
expectSent(keys("hello!") + [lineBreak] + keys("car nhaf"), [], left: "hello!\ncả nhà")
expectSent(keys("https://a.b/c") + [lineBreak] + keys("chaof banj"), [], left: "https://a.b/c\nchào bạn")

// A sent word doesn't come back, even if the setting would now spell it differently.
for leaving in [click(), modifier(.command)] {
    let field = MessageField(), composition = Composition()
    _ = field.send(keys("rust\r"), with: composition)
    composition.allowsTonesAnywhere = true
    _ = field.send([leaving], with: composition)
    if field.sent != ["rust"] || !field.view.string.isEmpty {
        failures += 1
        print("after leaving: sent \(field.sent), left “\(field.view.string)”")
    }
}

print(failures == 0 ? "Input method tests passed" : "\(failures) failed")
exit(failures == 0 ? 0 : 1)
