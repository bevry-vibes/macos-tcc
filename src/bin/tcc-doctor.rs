//! Print the TCC status for the current process.
//!
//! This binary does not request permissions. A request must run inside the app
//! that should receive the grant. Use `--reset` to clear a stale grant.

use std::process::ExitCode;

use macos_tcc::{Service, reset, status};

fn parse_service(value: &str) -> Option<Service> {
    let value = value.to_ascii_lowercase();
    for service in Service::ALL {
        if value == service.tccutil_name().to_ascii_lowercase()
            || value == service.label().to_ascii_lowercase()
            || value == format!("{:?}", service).to_ascii_lowercase()
        {
            return Some(service);
        }
    }
    None
}

fn usage() -> ExitCode {
    eprintln!("usage: tcc-doctor [--json]");
    eprintln!("       tcc-doctor --reset <service> <bundle-id>");
    eprintln!(
        "services: Accessibility (System & App Protection Override), ScreenCapture, ListenEvent, SystemPolicyAllFiles"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--reset") {
        if args.len() != 3 {
            return usage();
        }
        let Some(service) = parse_service(&args[1]) else {
            eprintln!("unknown service: {}", args[1]);
            return usage();
        };
        match reset(service, &args[2]) {
            Ok(()) => {
                println!("reset {} for {}", service.tccutil_name(), args[2]);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("reset failed: {error}");
                ExitCode::FAILURE
            }
        }
    } else {
        let json = args.iter().any(|arg| arg == "--json");
        if json {
            let entries = Service::ALL
                .iter()
                .map(|service| format!("\"{}\": \"{}\"", service.label(), status(*service)))
                .collect::<Vec<_>>()
                .join(", ");
            println!("{{{entries}}}");
        } else {
            println!("macOS TCC status for this process");
            for service in Service::ALL {
                println!("{:<18} {}", service.label(), status(service));
            }
            println!();
            println!("The doctor does not request permissions. Request from the app.");
            println!(
                "Reset (TCC service name): tcc-doctor --reset Accessibility com.example.myapp"
            );
        }
        ExitCode::SUCCESS
    }
}
