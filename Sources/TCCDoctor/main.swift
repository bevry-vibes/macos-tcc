import Darwin
import Foundation
import MacosTCC

let arguments = Array(CommandLine.arguments.dropFirst())

if arguments.first == "--reset" {
	guard arguments.count == 3 else {
		fputs("usage: tcc-doctor --reset <service> <bundle-id>\n", stderr)
		exit(2)
	}
	guard let service = TCCService(name: arguments[1]) else {
		fputs("unknown service: \(arguments[1])\n", stderr)
		exit(2)
	}
	do {
		try MacosTCC.reset(service, bundleIdentifier: arguments[2])
		print("reset \(service.tccutilName) for \(arguments[2])")
		exit(0)
	} catch {
		fputs("reset failed: \(error)\n", stderr)
		exit(1)
	}
}

if arguments.contains("--json") {
	let entries = TCCService.allCases.map { service in
		"\"\(service.label)\": \"\(MacosTCC.status(service))\""
	}.joined(separator: ", ")
	print("{\(entries)}")
	exit(0)
}

print("macOS TCC status for this process")
for service in TCCService.allCases {
	print(service.label.padding(toLength: 18, withPad: " ", startingAt: 0) + MacosTCC.status(service).description)
}
print("")
print("The doctor does not request permissions. Request from the app.")
print("Reset (TCC service name): tcc-doctor --reset Accessibility com.example.myapp")
