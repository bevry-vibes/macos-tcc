// swift-tools-version: 6.4
import PackageDescription

let package = Package(
	name: "MacosTCC",
	platforms: [.macOS(.v14)],
	products: [
		.library(name: "MacosTCC", targets: ["MacosTCC"]),
		.executable(name: "tcc-doctor", targets: ["TCCDoctor"]),
		.executable(name: "tcc-helper", targets: ["TCCHelper"]),
	],
	targets: [
		.target(name: "MacosTCC"),
		.executableTarget(name: "TCCDoctor", dependencies: ["MacosTCC"]),
		.executableTarget(name: "TCCHelper", dependencies: ["MacosTCC"]),
		.testTarget(name: "MacosTCCTests", dependencies: ["MacosTCC"]),
	]
)
