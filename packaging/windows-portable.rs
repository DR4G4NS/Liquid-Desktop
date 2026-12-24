// Build a separate GUI entry point. The CLI, daemon and Native Messaging
// launchers need normal inherited handles, including redirected stdin/stdout.
#![cfg_attr(all(windows, liquid_desktop), windows_subsystem = "windows")]

use std::io;
use std::process::{Command, ExitCode};

#[cfg(windows)]
#[path = "../crates/liquid-protocol/src/portable.rs"]
mod portable;

#[cfg(windows)]
fn wait_for_console_client() -> io::Result<()> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
    }
    extern "system" fn on_signal(event: u32) -> i32 {
        i32::from(event == 0) // CTRL_C_EVENT
    }
    // SAFETY: this stateless function has the Windows handler ABI and remains
    // valid for the launcher's lifetime. A non-null handler applies only to
    // this process, so the client still receives Ctrl+C and sets the exit code.
    if unsafe { SetConsoleCtrlHandler(on_signal, 1) } == 0 {
        let error = io::Error::last_os_error();
        // Detached clients have no console to handle (ERROR_INVALID_HANDLE).
        if error.raw_os_error() != Some(6) {
            return Err(error);
        }
    }
    Ok(())
}

fn launch() -> io::Result<i32> {
    let executable = std::env::current_exe()?;
    let root = executable
        .parent()
        .ok_or_else(|| io::Error::other("missing portable directory"))?;
    let name = executable
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if ![
        "liquid.exe",
        "liquidd.exe",
        "liquid-desktop.exe",
        "liquid-native-host.exe",
        "liquid-native-install.exe",
    ]
    .iter()
    .any(|allowed| name.eq_ignore_ascii_case(allowed))
    {
        return Err(io::Error::other("unrecognized portable launcher name"));
    }
    let program = root.join("bin").join(name);
    #[cfg(windows)]
    let data = portable::portable_data_dir(&program)
        .ok()
        .flatten()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, portable::INVALID_MARKER))?;
    #[cfg(not(windows))]
    let data = root.join("data");
    let mut child = Command::new(program);
    child
        .args(std::env::args_os().skip(1))
        .env("LIQUID_DATA_DIR", data);
    #[cfg(windows)]
    if name.eq_ignore_ascii_case("liquid.exe") || name.eq_ignore_ascii_case("liquidd.exe") {
        wait_for_console_client()?;
    }
    #[cfg(windows)]
    if name.eq_ignore_ascii_case("liquid-desktop.exe") {
        use std::os::windows::process::CommandExt;
        child.creation_flags(0x08000000); // CREATE_NO_WINDOW for console-subsystem builds.
    }
    let status = child.status()?;
    Ok(status.code().unwrap_or(1))
}

#[cfg(all(windows, liquid_desktop))]
fn desktop_error(error: &io::Error) {
    use std::os::windows::io::AsRawHandle;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            owner: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            flags: u32,
        ) -> i32;
    }
    let message = if error.kind() == io::ErrorKind::InvalidData {
        portable::INVALID_MARKER
    } else {
        concat!(
            "No se pudo abrir Liquid. Extrae el ZIP completo en una carpeta nueva.\n\n",
            "Liquid could not start. Extract the entire ZIP to a new folder."
        )
    };
    // A redirected caller should receive an error without waiting for a
    // dialog. Explorer launches this GUI program without a console.
    let stderr = io::stderr().as_raw_handle();
    if !stderr.is_null() && stderr as isize != -1 {
        eprintln!("{message}");
        return;
    }
    let text: Vec<_> = message.encode_utf16().chain([0]).collect();
    let caption: Vec<_> = "Liquid Portable\0".encode_utf16().collect();
    // SAFETY: null specifies no owner. Both static messages are encoded into
    // NUL-terminated buffers which outlive this synchronous call (ADR 0100).
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10); // MB_ICONERROR
    }
}

fn main() -> ExitCode {
    match launch() {
        Ok(status) => std::process::exit(status),
        Err(error) => {
            #[cfg(all(windows, liquid_desktop))]
            desktop_error(&error);
            #[cfg(not(all(windows, liquid_desktop)))]
            eprintln!("Liquid portable: {error}");
            ExitCode::FAILURE
        }
    }
}
