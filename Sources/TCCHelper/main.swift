import Foundation
import MacosTCC

let requested = CommandLine.arguments.dropFirst().first ?? "accessibility"
guard let service = TCCService(name: requested) else {
	fputs("unknown service: \(requested)\n", stderr)
	fputs("services: Accessibility (System & App Protection Override), ScreenCapture, ListenEvent, SystemPolicyAllFiles\n", stderr)
	exit(2)
}
let current = MacosTCC.status(service)
print("\(service.label): \(current)")

if current == .granted {
	print("Already granted.")
} else if service == .fullDiskAccess {
	print("Full Disk Access has no request API.")
	print("Enable this app in System Settings > Privacy & Security > Full Disk Access.")
} else {
	print("Requesting \(service.label)...")
	let result = MacosTCC.request(service)
	print("Result: \(result)")
	print("If macOS opened System Settings, enable this app, then relaunch it.")
}
