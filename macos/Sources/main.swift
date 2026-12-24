import Carbon
import InputMethodKit

/// Adds this app to the system's input sources, as macos/install.sh asks for.
func register() -> Int32 {
    guard TISRegisterInputSource(Bundle.main.bundleURL as CFURL) == noErr else {
        print("macOS refused to register \(Bundle.main.bundlePath)")
        return 1
    }
    let filter = [kTISPropertyBundleID: Bundle.main.bundleIdentifier!] as CFDictionary
    let sources = TISCreateInputSourceList(filter, true)?.takeRetainedValue() as? [TISInputSource] ?? []
    // macOS can report success and still leave the source off, so look at the result.
    if let source = sources.first, TISEnableInputSource(source) == noErr, isEnabled(source) {
        print("Added to the keyboard menu.")
    } else {
        print(
            """
            Installed. To turn it on, open System Settings › Keyboard › Text Input › Edit… › +, \
            then choose Vietnamese › VN Textify. If it isn't listed, quit System Settings and reopen it. \
            If that doesn't help, log out and back in.
            """)
    }
    return 0
}

func isEnabled(_ source: TISInputSource) -> Bool {
    guard let value = TISGetInputSourceProperty(source, kTISPropertyInputSourceIsEnabled) else { return false }
    return CFBooleanGetValue(Unmanaged<CFBoolean>.fromOpaque(value).takeUnretainedValue())
}

if CommandLine.arguments.contains("--register") {
    exit(register())
}

let connection = Bundle.main.object(forInfoDictionaryKey: "InputMethodConnectionName") as? String
guard let server = IMKServer(name: connection, bundleIdentifier: Bundle.main.bundleIdentifier) else {
    fatalError("Couldn't start the input method server")
}
withExtendedLifetime(server) { NSApplication.shared.run() }
