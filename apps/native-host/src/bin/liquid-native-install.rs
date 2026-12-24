//! Local user installer for the explicitly selected browser profile binding.

fn main() -> std::process::ExitCode {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        match liquid_protocol::browser_integration::install::run(std::env::args().skip(1)) {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).expect("JSON value")
                );
                std::process::ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("liquid-native-install: {e}");
                std::process::ExitCode::FAILURE
            }
        }
    }
    #[cfg(windows)]
    {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let result = if args.first().is_some_and(|c| c == "package") {
            liquid_protocol::browser_integration::windows_package::plan(args.into_iter())
        } else {
            liquid_protocol::browser_integration::windows_registration::cli(args.into_iter())
        };
        match result {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).expect("package plan")
                );
                std::process::ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("liquid-native-install: {e}");
                std::process::ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        eprintln!("native_platform_unsupported");
        std::process::ExitCode::FAILURE
    }
}
