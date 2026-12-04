#![cfg_attr(windows, windows_subsystem = "windows")]

mod phonetic;

#[cfg(windows)]
mod windows_app;

#[cfg(windows)]
fn main() {
    if let Err(error) = windows_app::run() {
        windows_app::show_error(&error);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Suborno is a Windows-only application.");
}
