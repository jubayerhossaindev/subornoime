use std::env;

use windows::{
    Win32::{
        UI::WindowsAndMessaging::MessageBoxW,
        UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK},
    },
    core::PCWSTR,
};

fn main() {
    if env::args().any(|argument| argument == "--self-test") {
        if let Err(error) = SubornoTsf::verify_registered_service() {
            eprintln!("Suborno TSF activation check failed: {error}");
            std::process::exit(1);
        }
        std::process::exit(0);
    }

    let message: Vec<u16> = "Suborno Bengali TSF Text Service is installed.\n\nActivate the Suborno (Bengali, Bangladesh) input profile in Windows language settings.\n\nCtrl+Alt+B toggles Bengali input mode.".encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "Suborno".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(message.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
