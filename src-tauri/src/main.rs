#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
use windows::Win32::{
    Foundation::{CloseHandle, HWND},
    Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY},
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

#[cfg(target_os = "windows")]
fn is_elevated() -> bool {
    unsafe {
        let mut token_handle = Default::default();
        let ok = OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token_handle);
        if ok.is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token_handle,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        let result = ok.is_ok() && elevation.TokenIsElevated != 0;
        let _ = CloseHandle(token_handle);
        result
    }
}

#[cfg(target_os = "windows")]
fn run_as_admin() -> bool {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_NORMAL};

    let exe_path = std::env::current_exe().unwrap_or_default();
    let exe_str: Vec<u16> = std::ffi::OsStr::new(&exe_path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();

    unsafe {
        let result = ShellExecuteW(
            HWND(ptr::null_mut()),
            windows::core::PCWSTR(verb.as_ptr()),
            windows::core::PCWSTR(exe_str.as_ptr()),
            windows::core::PCWSTR(ptr::null()),
            windows::core::PCWSTR(ptr::null()),
            SW_NORMAL,
        );
        result.0 as isize > 32
    }
}

#[cfg(target_os = "windows")]
fn ensure_admin() {
    if is_elevated() {
        return;
    }
    if run_as_admin() {
        std::process::exit(0);
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    {
        ensure_admin();
    }
    game_launcher_lib::run()
}
