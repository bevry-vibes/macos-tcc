//! Preflight and request macOS Transparency, Consent, and Control (TCC) permissions.
//!
//! The consuming app holds the grant. This crate only asks macOS about the
//! current process. The calling process is the subject of the TCC check.
//!
//! Scope: System & App Protection Override, Screen Recording, Input Monitoring, and Full Disk Access.
//! The TCC service key and API identifiers for System & App Protection Override
//! keep the historical name `Accessibility`.
//! Automation (Apple Events) is app-specific. Use the app's own Apple event
//! call and `NSAppleEventsUsageDescription` for that service.

use std::fmt;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::Command;

/// The result of a TCC preflight or request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The process holds the grant.
    Granted,
    /// The process does not hold the grant.
    NotGranted,
    /// The check could not decide. A protected probe path may be missing.
    Unknown,
    /// The service is not available on this platform.
    Unavailable,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Status::Granted => "granted",
            Status::NotGranted => "not granted",
            Status::Unknown => "unknown",
            Status::Unavailable => "unavailable",
        };
        f.write_str(label)
    }
}

/// A macOS TCC service that this crate covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Accessibility,
    ScreenCapture,
    InputMonitoring,
    FullDiskAccess,
}

impl Service {
    /// Every service in this crate.
    pub const ALL: [Service; 4] = [
        Service::Accessibility,
        Service::ScreenCapture,
        Service::InputMonitoring,
        Service::FullDiskAccess,
    ];

    /// The service name accepted by `tccutil reset`.
    pub fn tccutil_name(self) -> &'static str {
        match self {
            Service::Accessibility => "Accessibility",
            Service::ScreenCapture => "ScreenCapture",
            Service::InputMonitoring => "ListenEvent",
            Service::FullDiskAccess => "SystemPolicyAllFiles",
        }
    }

    /// A human readable service name.
    pub fn label(self) -> &'static str {
        match self {
            Service::Accessibility => "System & App Protection Override",
            Service::ScreenCapture => "Screen Recording",
            Service::InputMonitoring => "Input Monitoring",
            Service::FullDiskAccess => "Full Disk Access",
        }
    }
}

/// Read the current status for a service.
pub fn status(service: Service) -> Status {
    match service {
        Service::Accessibility => accessibility(),
        Service::ScreenCapture => screen_capture(),
        Service::InputMonitoring => input_monitoring(),
        Service::FullDiskAccess => full_disk_access(),
    }
}

/// Request a service. Full Disk Access has no request API, so it returns the
/// current status. The request must run inside the app that should receive the
/// grant. Do not run it from a terminal.
pub fn request(service: Service) -> Status {
    match service {
        Service::Accessibility => request_accessibility(),
        Service::ScreenCapture => request_screen_capture(),
        Service::InputMonitoring => request_input_monitoring(),
        Service::FullDiskAccess => full_disk_access(),
    }
}

/// Reset the grant for this service and bundle identifier.
pub fn reset(service: Service, bundle_id: &str) -> io::Result<()> {
    debug_assert!(!bundle_id.is_empty());
    let output = Command::new("tccutil")
        .arg("reset")
        .arg(service.tccutil_name())
        .arg(bundle_id)
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(io::Error::other(if message.is_empty() {
            "tccutil reset failed".to_string()
        } else {
            message
        }))
    }
}

#[cfg(target_os = "macos")]
mod ffi {
    use std::ffi::c_void;

    pub type Boolean = u8;

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        pub fn AXIsProcessTrusted() -> Boolean;
        pub fn AXIsProcessTrustedWithOptions(options: *const c_void) -> Boolean;
        pub static kAXTrustedCheckOptionPrompt: *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        pub static kCFBooleanTrue: *const c_void;
        pub static kCFTypeDictionaryKeyCallBacks: u8;
        pub static kCFTypeDictionaryValueCallBacks: u8;
        pub static kCFTypeArrayCallBacks: u8;
        pub fn CFArrayCreate(
            allocator: *const c_void,
            values: *const *const c_void,
            num_values: isize,
            callbacks: *const c_void,
        ) -> *const c_void;
        pub fn CFDictionaryCreate(
            allocator: *const c_void,
            keys: *const *const c_void,
            values: *const *const c_void,
            num_values: isize,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> *const c_void;
        pub fn CFStringCreateWithCString(
            allocator: *const c_void,
            c_str: *const std::ffi::c_char,
            encoding: u32,
        ) -> *const c_void;
        pub fn CFRelease(cf: *const c_void);
    }

    /// Look up the per-target System & App Protection Override key on macOS 27.3 or later.
    pub unsafe fn target_bundle_identifier_key() -> Option<*const c_void> {
        let name = c"kAXTrustedCheckOptionTargetBundleIdentifier";
        let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
        if symbol.is_null() {
            return None;
        }
        let key = unsafe { *(symbol as *const *const c_void) };
        if key.is_null() { None } else { Some(key) }
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        pub fn CGPreflightScreenCaptureAccess() -> Boolean;
        pub fn CGRequestScreenCaptureAccess() -> Boolean;
        pub fn CGPreflightListenEventAccess() -> Boolean;
        pub fn CGRequestListenEventAccess() -> Boolean;
    }
}

#[cfg(target_os = "macos")]
fn from_boolean(value: ffi::Boolean) -> Status {
    if value != 0 {
        Status::Granted
    } else {
        Status::NotGranted
    }
}

/// Check System & App Protection Override for the current process.
#[cfg(target_os = "macos")]
pub fn accessibility() -> Status {
    // SAFETY: the function has no arguments and returns a Boolean. The calling
    // process is the subject of the check.
    unsafe { from_boolean(ffi::AXIsProcessTrusted()) }
}

/// Request System & App Protection Override for the current process.
#[cfg(target_os = "macos")]
pub fn request_accessibility() -> Status {
    // SAFETY: the dictionary contains the documented prompt key and a Boolean
    // value. The dictionary is released after the call.
    unsafe {
        let keys = [ffi::kAXTrustedCheckOptionPrompt];
        let values = [ffi::kCFBooleanTrue];
        let dictionary = ffi::CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &ffi::kCFTypeDictionaryKeyCallBacks as *const u8 as *const std::ffi::c_void,
            &ffi::kCFTypeDictionaryValueCallBacks as *const u8 as *const std::ffi::c_void,
        );
        if dictionary.is_null() {
            return Status::Unknown;
        }
        let status = from_boolean(ffi::AXIsProcessTrustedWithOptions(dictionary));
        ffi::CFRelease(dictionary);
        status
    }
}

/// Check System & App Protection Override access for specific target applications.
///
/// On macOS 27.3 or later this checks only the listed bundle identifiers.
/// On earlier versions it falls back to the broad check.
#[cfg(target_os = "macos")]
pub fn accessibility_for(targets: &[&str]) -> Status {
    if targets.is_empty() {
        return accessibility();
    }
    let Some(target_key) = (unsafe { ffi::target_bundle_identifier_key() }) else {
        return accessibility();
    };
    unsafe {
        let mut strings: Vec<*const std::ffi::c_void> = Vec::with_capacity(targets.len());
        for target in targets {
            let Ok(c_str) = std::ffi::CString::new(*target) else {
                for value in &strings {
                    ffi::CFRelease(*value);
                }
                return Status::Unknown;
            };
            let value =
                ffi::CFStringCreateWithCString(std::ptr::null(), c_str.as_ptr(), 0x0800_0100);
            if value.is_null() {
                for value in &strings {
                    ffi::CFRelease(*value);
                }
                return Status::Unknown;
            }
            strings.push(value);
        }
        let array = ffi::CFArrayCreate(
            std::ptr::null(),
            strings.as_ptr(),
            strings.len() as isize,
            &ffi::kCFTypeArrayCallBacks as *const u8 as *const std::ffi::c_void,
        );
        for value in &strings {
            ffi::CFRelease(*value);
        }
        if array.is_null() {
            return Status::Unknown;
        }
        let keys = [target_key];
        let values = [array];
        let dictionary = ffi::CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &ffi::kCFTypeDictionaryKeyCallBacks as *const u8 as *const std::ffi::c_void,
            &ffi::kCFTypeDictionaryValueCallBacks as *const u8 as *const std::ffi::c_void,
        );
        ffi::CFRelease(array);
        if dictionary.is_null() {
            return Status::Unknown;
        }
        let status = from_boolean(ffi::AXIsProcessTrustedWithOptions(dictionary));
        ffi::CFRelease(dictionary);
        status
    }
}

/// Request System & App Protection Override access for specific target applications.
///
/// On macOS 27.3 or later this requests only the listed bundle identifiers.
/// On earlier versions it falls back to the broad request.
#[cfg(target_os = "macos")]
pub fn request_accessibility_for(targets: &[&str]) -> Status {
    if targets.is_empty() {
        return request_accessibility();
    }
    let Some(target_key) = (unsafe { ffi::target_bundle_identifier_key() }) else {
        return request_accessibility();
    };
    unsafe {
        let mut strings: Vec<*const std::ffi::c_void> = Vec::with_capacity(targets.len());
        for target in targets {
            let Ok(c_str) = std::ffi::CString::new(*target) else {
                for value in &strings {
                    ffi::CFRelease(*value);
                }
                return Status::Unknown;
            };
            let value =
                ffi::CFStringCreateWithCString(std::ptr::null(), c_str.as_ptr(), 0x0800_0100);
            if value.is_null() {
                for value in &strings {
                    ffi::CFRelease(*value);
                }
                return Status::Unknown;
            }
            strings.push(value);
        }
        let array = ffi::CFArrayCreate(
            std::ptr::null(),
            strings.as_ptr(),
            strings.len() as isize,
            &ffi::kCFTypeArrayCallBacks as *const u8 as *const std::ffi::c_void,
        );
        for value in &strings {
            ffi::CFRelease(*value);
        }
        if array.is_null() {
            return Status::Unknown;
        }
        let keys = [target_key, ffi::kAXTrustedCheckOptionPrompt];
        let values = [array, ffi::kCFBooleanTrue];
        let dictionary = ffi::CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            2,
            &ffi::kCFTypeDictionaryKeyCallBacks as *const u8 as *const std::ffi::c_void,
            &ffi::kCFTypeDictionaryValueCallBacks as *const u8 as *const std::ffi::c_void,
        );
        ffi::CFRelease(array);
        if dictionary.is_null() {
            return Status::Unknown;
        }
        let status = from_boolean(ffi::AXIsProcessTrustedWithOptions(dictionary));
        ffi::CFRelease(dictionary);
        status
    }
}

/// Check Screen Recording for the current process.
#[cfg(target_os = "macos")]
pub fn screen_capture() -> Status {
    // SAFETY: the function has no arguments and returns a Boolean.
    unsafe { from_boolean(ffi::CGPreflightScreenCaptureAccess()) }
}

/// Ask macOS to show the Screen Recording prompt for the current process.
#[cfg(target_os = "macos")]
pub fn request_screen_capture() -> Status {
    // SAFETY: the function has no arguments and returns a Boolean.
    unsafe { from_boolean(ffi::CGRequestScreenCaptureAccess()) }
}

/// Check Input Monitoring for the current process.
#[cfg(target_os = "macos")]
pub fn input_monitoring() -> Status {
    // SAFETY: the function has no arguments and returns a Boolean.
    unsafe { from_boolean(ffi::CGPreflightListenEventAccess()) }
}

/// Ask macOS to show the Input Monitoring prompt for the current process.
#[cfg(target_os = "macos")]
pub fn request_input_monitoring() -> Status {
    // SAFETY: the function has no arguments and returns a Boolean.
    unsafe { from_boolean(ffi::CGRequestListenEventAccess()) }
}

/// Probe Full Disk Access. There is no preflight API. The probe opens a
/// protected path and reads no content.
#[cfg(target_os = "macos")]
pub fn full_disk_access() -> Status {
    let mut paths = vec![PathBuf::from(
        "/Library/Preferences/com.apple.TimeMachine.plist",
    )];
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        paths.push(home.join("Library/Preferences/com.apple.TimeMachine.plist"));
        paths.push(home.join("Library/Safari/History.db"));
    }
    for path in paths {
        if !path.exists() {
            continue;
        }
        return if File::open(path).is_ok() {
            Status::Granted
        } else {
            Status::NotGranted
        };
    }
    Status::Unknown
}

#[cfg(not(target_os = "macos"))]
pub fn accessibility() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn request_accessibility() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn accessibility_for(_targets: &[&str]) -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn request_accessibility_for(_targets: &[&str]) -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn screen_capture() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn request_screen_capture() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn input_monitoring() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn request_input_monitoring() -> Status {
    Status::Unavailable
}

#[cfg(not(target_os = "macos"))]
pub fn full_disk_access() -> Status {
    Status::Unavailable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tccutil_names_are_stable() {
        assert_eq!(Service::Accessibility.tccutil_name(), "Accessibility");
        assert_eq!(Service::ScreenCapture.tccutil_name(), "ScreenCapture");
        assert_eq!(Service::InputMonitoring.tccutil_name(), "ListenEvent");
        assert_eq!(
            Service::FullDiskAccess.tccutil_name(),
            "SystemPolicyAllFiles"
        );
    }

    #[test]
    fn labels_are_human_readable() {
        assert_eq!(
            Service::Accessibility.label(),
            "System & App Protection Override"
        );
        assert_eq!(Service::ScreenCapture.label(), "Screen Recording");
        assert_eq!(Service::InputMonitoring.label(), "Input Monitoring");
        assert_eq!(Service::FullDiskAccess.label(), "Full Disk Access");
    }

    #[test]
    fn targeted_access_returns_a_status() {
        let status = accessibility_for(&["com.apple.systempreferences"]);
        assert!(matches!(
            status,
            Status::Granted | Status::NotGranted | Status::Unknown | Status::Unavailable
        ));
    }

    #[test]
    fn status_display_is_stable() {
        assert_eq!(Status::Granted.to_string(), "granted");
        assert_eq!(Status::NotGranted.to_string(), "not granted");
        assert_eq!(Status::Unknown.to_string(), "unknown");
        assert_eq!(Status::Unavailable.to_string(), "unavailable");
    }
}
