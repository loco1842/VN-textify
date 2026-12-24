import AppKit

/// Behaves like a text field: composing text sits at the end until it is replaced or committed.
final class Field: TextTarget {
    var text = ""
    var composing = ""
    func insert(_ new: String) { text += new; composing = "" }
    func showComposing(_ new: String) { composing = new }
}

func key(_ characters: String, _ modifiers: NSEvent.ModifierFlags = []) -> NSEvent {
    NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: modifiers, timestamp: 0, windowNumber: 0, context: nil,
        characters: characters, charactersIgnoringModifiers: characters, isARepeat: false, keyCode: 0)!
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
        case "\u{7F}": if !field.text.isEmpty { field.text.removeLast() }
        case "\u{1B}", "\u{F702}": break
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

let delete = key("\u{7F}"), escape = key("\u{1B}"), left = key("\u{F702}")

expect(send(keys("tooi ddang hocj")), "tôi đang ", composing: "học")
expect(send(keys("tooi ddang hocj code, hero.\r")), "tôi đang học code, hero.\r")
expect(send(keys("tieengs") + [delete]), "", composing: "tiến")
expect(send(keys("a") + [delete]), "", composing: "")
expect(send(keys("cais ") + [delete, delete]), "cá")
expect(send(keys("sex") + [escape]), "sex")
expect(send(keys("cais") + [left] + keys("x")), "cái", composing: "x")
expect(send(keys("cais") + [click()] + keys("x")), "cái", composing: "x")
expect(send(keys("cais") + [key("s", .command)]), "cái")
expect(send([key("™", .option)] + keys("cais ")), "™cái ")
expect(send(keys("Max's cais ")), "Max's cái ")
expect(send(keys("hoaf.")), "", composing: "hòa.")
expect(send(keys("hoaf.nguyen@x.vn cais-")), "hoaf.nguyen@x.vn ", composing: "cái-")
expect(send(keys("xong rooif.\r")), "xong rồi.\r")
expect(send(keys("mas") + [escape] + keys("ter ")), "master ")
expect(send(keys("'taast car' ")), "'tất cả' ")
expect(send(keys("a@b.vn") + [key("\u{3}")] + keys("cais ")), "a@b.vn\u{3}cái ")
// A click leaves the URL behind, so the next word isn't taken for part of it.
expect(send(keys("https://a.b/c") + [click()] + keys("cais ")), "https://a.b/ccái ")

expect(send(keys("cais-dat") + [escape]), "cais-dat")

func modifier(_ flags: NSEvent.ModifierFlags) -> NSEvent {
    NSEvent.keyEvent(
        with: .flagsChanged, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0, context: nil,
        characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: 55)!
}
// The app takes the letter of a shortcut, so only the Command key shows that one was used.
expect(send(keys("https://a.b/c") + [modifier(.command), modifier([])] + keys("cais ")), "https://a.b/ccái ")
expect(send(keys("cais") + [modifier(.command)]), "cái")
expect(send(keys("cais") + [modifier(.shift), modifier([])]), "", composing: "cái")

let abandoned = Composition()
_ = send(keys("a@b.vn cais"), with: abandoned)
abandoned.discard()
expect(send(keys("banj "), with: abandoned), "bạn ")

expect(send(keys("rust ruts ")), "rust rút ")
expect(send(keys("theme ")), "", composing: "thêm ")
expect(send(keys("theme  nhes ")), "theme nhé ")
expect(send(keys("theme nuwax\r")), "thêm nữa\r")
expect(send(keys("theme \r")), "thêm \r")
expect(send(keys("theme ") + [click()] + keys("x")), "thêm ", composing: "x")
let anywhere = Composition()
anywhere.allowsTonesAnywhere = true
expect(send(keys("rust ") + [click()] + keys("rust "), with: anywhere), "rút rút ")

print(failures == 0 ? "Input method tests passed" : "\(failures) failed")
exit(failures == 0 ? 0 : 1)
