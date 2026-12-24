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
    guard let source = sources.first, TISEnableInputSource(source) == noErr else {
        print("Registered. Log out and back in, then add it in System Settings › Keyboard › Input Sources.")
        return 0
    }
    print("Added to the keyboard menu.")
    return 0
}

if CommandLine.arguments.contains("--register") {
    exit(register())
}

let connection = Bundle.main.object(forInfoDictionaryKey: "InputMethodConnectionName") as? String
guard let server = IMKServer(name: connection, bundleIdentifier: Bundle.main.bundleIdentifier) else {
    fatalError("Couldn't start the input method server")
}
withExtendedLifetime(server) { NSApplication.shared.run() }
