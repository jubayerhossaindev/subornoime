use std::{env, ffi::c_void, mem};

use windows::{
    Win32::{
        UI::WindowsAndMessaging::MessageBoxW,
        UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK},
    },
    core::PCWSTR,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(file_name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, procedure_name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

type NativeTsfSelfTest = unsafe extern "system" fn() -> i32;

fn run_native_dll_self_test() -> Result<(), String> {
    let executable = env::current_exe()
        .map_err(|error| format!("Cannot locate Suborno.exe: {error}"))?;
    let dll_path = executable.with_file_name("SubornoTsf.dll");
    let dll_name: Vec<u16> = dll_path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();

    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        return Err(format!(
            "Cannot load registered TSF DLL {}: {}",
            dll_path.display(),
            std::io::Error::last_os_error()
        ));
    }

    let address = unsafe { GetProcAddress(module, b"SubornoRunSelfTest\0".as_ptr()) };
    if address.is_null() {
        let error = std::io::Error::last_os_error();
        unsafe {
            FreeLibrary(module);
        }
        return Err(format!("SubornoRunSelfTest export is missing: {error}"));
    }

    // The export has a fixed, version-controlled system ABI: HRESULT(void).
    let self_test: NativeTsfSelfTest = unsafe { mem::transmute(address) };
    let result = unsafe { self_test() };
    unsafe {
        FreeLibrary(module);
    }

    if result >= 0 {
        Ok(())
    } else {
        Err(format!(
            "Native TSF DLL self-test failed with HRESULT 0x{:08X}",
            result as u32
        ))
    }
}

use std::os::windows::ffi::OsStrExt;

fn main() {
    if env::args().any(|argument| argument == "--self-test") {
        if let Err(error) = run_native_dll_self_test() {
            eprintln!("Suborno TSF activation check failed: {error}");
            std::process::exit(1);
        }
        std::process::exit(0);
    }

    let message: Vec<u16> = "Suborno Bengali TSF Text Service is installed.\n\nActivate the Suborno (Bengali, Bangladesh) input profile in Windows language settings.\n\nCtrl+Alt+B toggles Bengali input mode."
        .encode_utf16()
        .chain(Some(0))
        .collect();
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
