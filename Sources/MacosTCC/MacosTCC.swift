@preconcurrency import ApplicationServices
@preconcurrency import CoreGraphics
import Foundation

/// A macOS Transparency, Consent, and Control (TCC) service covered by this package.
public enum TCCService: String, CaseIterable {
	case accessibility
	case screenCapture
	case inputMonitoring
	case fullDiskAccess

	/// The service name accepted by `tccutil reset`.
	public var tccutilName: String {
		switch self {
		case .accessibility: return "Accessibility"
		case .screenCapture: return "ScreenCapture"
		case .inputMonitoring: return "ListenEvent"
		case .fullDiskAccess: return "SystemPolicyAllFiles"
		}
	}

	/// A human readable service name.
	public var label: String {
		switch self {
		case .accessibility: return "System & App Protection Override"
		case .screenCapture: return "Screen Recording"
		case .inputMonitoring: return "Input Monitoring"
		case .fullDiskAccess: return "Full Disk Access"
		}
	}

	public init?(name: String) {
		let value = name.lowercased()
		for service in TCCService.allCases {
			if value == service.tccutilName.lowercased()
				|| value == service.label.lowercased()
				|| value == service.rawValue.lowercased()
			{
				self = service
				return
			}
		}
		return nil
	}
}

/// The result of a TCC preflight or request.
public enum TCCStatus: String {
	case granted
	case notGranted = "not granted"
	case unknown
	case unavailable

	public var description: String { rawValue }
}

/// TCC preflight, request, and reset helpers for the current process.
public enum MacosTCC {
	/// Read the current status for a service.
	public static func status(_ service: TCCService) -> TCCStatus {
		switch service {
		case .accessibility: return accessibility()
		case .screenCapture: return screenCapture()
		case .inputMonitoring: return inputMonitoring()
		case .fullDiskAccess: return fullDiskAccess()
		}
	}

	/// Request a service. Full Disk Access has no request API.
	///
	/// Run this inside the app that should receive the grant. Do not run it from
	/// a terminal.
	public static func request(_ service: TCCService) -> TCCStatus {
		switch service {
		case .accessibility: return requestAccessibility()
		case .screenCapture: return requestScreenCapture()
		case .inputMonitoring: return requestInputMonitoring()
		case .fullDiskAccess: return fullDiskAccess()
		}
	}

	public static func accessibility() -> TCCStatus {
		AXIsProcessTrusted() ? .granted : .notGranted
	}

	public static func requestAccessibility() -> TCCStatus {
		let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
		return AXIsProcessTrustedWithOptions(options) ? .granted : .notGranted
	}

	/// Check System & App Protection Override access for specific target applications.
	///
	/// On macOS 27.3 or later this checks only the listed bundle identifiers.
	/// On earlier versions it falls back to the broad check.
	public static func accessibility(targets: [String]) -> TCCStatus {
		guard !targets.isEmpty else { return accessibility() }
		if #available(macOS 27.3, *) {
			let options = [kAXTrustedCheckOptionTargetBundleIdentifier as String: targets] as CFDictionary
			return AXIsProcessTrustedWithOptions(options) ? .granted : .notGranted
		}
		return accessibility()
	}

	/// Request System & App Protection Override access for specific target applications.
	///
	/// On macOS 27.3 or later this requests only the listed bundle identifiers.
	/// On earlier versions it falls back to the broad request.
	public static func requestAccessibility(targets: [String]) -> TCCStatus {
		guard !targets.isEmpty else { return requestAccessibility() }
		if #available(macOS 27.3, *) {
			let options = [
				kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true,
				kAXTrustedCheckOptionTargetBundleIdentifier as String: targets,
			] as CFDictionary
			return AXIsProcessTrustedWithOptions(options) ? .granted : .notGranted
		}
		return requestAccessibility()
	}

	public static func screenCapture() -> TCCStatus {
		CGPreflightScreenCaptureAccess() ? .granted : .notGranted
	}

	public static func requestScreenCapture() -> TCCStatus {
		CGRequestScreenCaptureAccess() ? .granted : .notGranted
	}

	public static func inputMonitoring() -> TCCStatus {
		CGPreflightListenEventAccess() ? .granted : .notGranted
	}

	public static func requestInputMonitoring() -> TCCStatus {
		CGRequestListenEventAccess() ? .granted : .notGranted
	}

	/// Probe Full Disk Access. There is no preflight API. The probe opens a
	/// protected path and reads no content.
	public static func fullDiskAccess() -> TCCStatus {
		var paths = ["/Library/Preferences/com.apple.TimeMachine.plist"]
		if let home = ProcessInfo.processInfo.environment["HOME"] {
			paths.append("\(home)/Library/Preferences/com.apple.TimeMachine.plist")
			paths.append("\(home)/Library/Safari/History.db")
		}
		for path in paths where FileManager.default.fileExists(atPath: path) {
			if let handle = FileHandle(forReadingAtPath: path) {
				try? handle.close()
				return .granted
			}
			return .notGranted
		}
		return .unknown
	}

	/// Reset the grant for a service and bundle identifier.
	public static func reset(_ service: TCCService, bundleIdentifier: String) throws {
		let process = Process()
		process.executableURL = URL(fileURLWithPath: "/usr/bin/tccutil")
		process.arguments = ["reset", service.tccutilName, bundleIdentifier]
		let errorPipe = Pipe()
		process.standardError = errorPipe
		try process.run()
		process.waitUntilExit()
		if process.terminationStatus != 0 {
			let data = errorPipe.fileHandleForReading.readDataToEndOfFile()
			let message = String(data: data, encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines)
			throw TCCError(message: message?.isEmpty == false ? message! : "tccutil reset failed")
		}
	}
}

public struct TCCError: Error, CustomStringConvertible {
	public let message: String
	public var description: String { message }
}
