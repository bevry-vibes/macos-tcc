import XCTest
@testable import MacosTCC

final class MacosTCCTests: XCTestCase {
	func testTCCUtilNames() {
		XCTAssertEqual(TCCService.accessibility.tccutilName, "Accessibility")
		XCTAssertEqual(TCCService.screenCapture.tccutilName, "ScreenCapture")
		XCTAssertEqual(TCCService.inputMonitoring.tccutilName, "ListenEvent")
		XCTAssertEqual(TCCService.fullDiskAccess.tccutilName, "SystemPolicyAllFiles")
	}

	func testLabels() {
		XCTAssertEqual(TCCService.accessibility.label, "System & App Protection Override")
		XCTAssertEqual(TCCService.screenCapture.label, "Screen Recording")
		XCTAssertEqual(TCCService.inputMonitoring.label, "Input Monitoring")
	}

	func testServiceNames() {
		XCTAssertEqual(TCCService(name: "Accessibility"), .accessibility)
		XCTAssertEqual(TCCService(name: "Screen Recording"), .screenCapture)
		XCTAssertEqual(TCCService(name: "ListenEvent"), .inputMonitoring)
		XCTAssertNil(TCCService(name: "Automation"))
	}

	func testTargetedAccessReturnsStatus() {
		let status = MacosTCC.accessibility(targets: ["com.apple.systempreferences"])
		XCTAssertTrue([.granted, .notGranted, .unknown, .unavailable].contains(status))
	}
}
