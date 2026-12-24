/* global $, ObjC, delay */
// The Tinycast side: copies the selection, decodes it, pastes the result over it. Runs in
// osascript's JavaScript, bundled with the engine by scripts/build-tinycast.mjs.
import { telexTransform } from "./telex.js";

const KEY_C = 8;
const KEY_V = 9;

/** The input method's setting for tone keys in the middle of a word. This command follows it too. */
function readTonesAnywhere() {
  ObjC.import("Foundation");
  const settings = $.NSUserDefaults.alloc.initWithSuiteName("com.locnguyen1842.inputmethod.VNTextify");
  return Boolean(settings.boolForKey("TonesAnywhere"));
}

const transform = (text) => telexTransform(text, [], { tonesAnywhere: readTonesAnywhere() });

/** Polls until `ready` answers true, for at most `seconds`. */
function waitUntil(ready, seconds) {
  for (let waited = 0; waited < seconds; waited += 0.02) {
    if (ready()) return true;
    delay(0.02);
  }
  return ready();
}

function pressCommand(keyCode) {
  for (const isDown of [true, false]) {
    const event = $.CGEventCreateKeyboardEvent($(), keyCode, isDown);
    $.CGEventSetFlags(event, $.kCGEventFlagMaskCommand);
    $.CGEventPost($.kCGHIDEventTap, event);
  }
}

/** The shortcut's own ⌥ or ⇧ would turn our ⌘C into another shortcut, so wait for its release. */
function waitForModifierRelease() {
  const held =
    $.kCGEventFlagMaskCommand | $.kCGEventFlagMaskAlternate | $.kCGEventFlagMaskShift | $.kCGEventFlagMaskControl;
  const source = $.kCGEventSourceStateCombinedSessionState;
  return waitUntil(() => (Number($.CGEventSourceFlagsState(source)) & held) === 0, 2);
}

function transformSelection() {
  ObjC.import("AppKit");
  ObjC.import("ApplicationServices");

  if (!$.AXIsProcessTrusted()) {
    throw new Error("Allow Tinycast in System Settings › Privacy & Security › Accessibility.");
  }
  if (!waitForModifierRelease()) return "Release the shortcut keys and try again";

  const pasteboard = $.NSPasteboard.generalPasteboard;
  const before = pasteboard.changeCount;
  pressCommand(KEY_C);
  if (!waitUntil(() => pasteboard.changeCount !== before, 1)) return "No text selected";

  const selected = ObjC.unwrap(pasteboard.stringForType($.NSPasteboardTypeString));
  if (!selected) return "No text selected";
  const result = transform(selected);
  if (result === selected) return "Nothing to transform";

  // The result stays on the clipboard, so it can be pasted by hand where ⌘V is refused.
  pasteboard.clearContents;
  pasteboard.setStringForType($(result), $.NSPasteboardTypeString);
  pressCommand(KEY_V);
  // Posted events are delivered asynchronously; leaving at once can drop them.
  delay(0.1);
  return "Transformed";
}

/** With arguments, prints them transformed instead of touching the selection. */
export function run(argv) {
  return argv.length > 0 ? transform(argv.join(" ")) : transformSelection();
}
