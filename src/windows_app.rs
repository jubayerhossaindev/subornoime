use std::{
    mem::size_of,
    ptr::{null, null_mut},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicIsize, Ordering},
    },
};

use windows_sys::Win32::{
    Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::UpdateWindow,
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentProcessId},
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, GetKeyboardLayout, GetKeyboardState, INPUT, INPUT_0, INPUT_KEYBOARD,
            KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput, ToUnicodeEx, VK_BACK,
            VK_CONTROL, VK_LWIN, VK_MENU, VK_RETURN, VK_RWIN, VK_SPACE, VK_TAB,
        },
        WindowsAndMessaging::{
            CW_USEDEFAULT, CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow,
            DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId,
            KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLKHF_UP, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT,
            PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOW, SetWindowTextW,
            SetWindowsHookExW, ShowWindow, TranslateMessage, UnhookWindowsHookEx, UpdateWindow,
            WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY,
            WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_SYSKEYDOWN,
            WM_SYSKEYUP, WM_XBUTTONDOWN, WNDCLASSW, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_TABSTOP,
            WS_VISIBLE,
        },
    },
};

use crate::phonetic::transliterate_word;

const WINDOW_CLASS: &str = "SubornoRustWindow";
const WINDOW_TITLE: &str = "Suborno";
const TOGGLE_BUTTON_ID: usize = 1001;
const WM_REFRESH_STATE: u32 = WM_APP + 1;
const VK_B_CODE: u16 = 0x42;
const VK_ESCAPE_CODE: u16 = 0x1B;

static ENGINE_ENABLED: AtomicBool = AtomicBool::new(true);
static HOTKEY_HELD: AtomicBool = AtomicBool::new(false);
static APP_WINDOW: AtomicIsize = AtomicIsize::new(0);
static STATUS_CONTROL: AtomicIsize = AtomicIsize::new(0);
static TOGGLE_CONTROL: AtomicIsize = AtomicIsize::new(0);
static HOOK_STATE: OnceLock<Mutex<HookState>> = OnceLock::new();

#[derive(Default)]
struct HookState {
    word: String,
    foreground_window: isize,
}

enum ReplayKey {
    Virtual(u16),
    Character(char),
}

fn hook_state() -> &'static Mutex<HookState> {
    HOOK_STATE.get_or_init(|| Mutex::new(HookState::default()))
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn enabled_message() -> &'static str {
    if ENGINE_ENABLED.load(Ordering::Relaxed) {
        "বাংলা মোড চালু আছে। যেকোনো অ্যাপে ami লিখে Space চাপুন।"
    } else {
        "বাংলা মোড বন্ধ আছে। Ctrl+Alt+B চাপলে আবার চালু হবে।"
    }
}

unsafe fn refresh_controls() {
    let status_handle = STATUS_CONTROL.load(Ordering::Relaxed) as HWND;
    let button_handle = TOGGLE_CONTROL.load(Ordering::Relaxed) as HWND;

    if !status_handle.is_null() {
        let status = wide(enabled_message());
        unsafe {
            SetWindowTextW(status_handle, status.as_ptr());
        }
    }

    if !button_handle.is_null() {
        let button_text = if ENGINE_ENABLED.load(Ordering::Relaxed) {
            "বাংলা মোড বন্ধ করুন"
        } else {
            "বাংলা মোড চালু করুন"
        };
        let text = wide(button_text);
        unsafe {
            SetWindowTextW(button_handle, text.as_ptr());
        }
    }
}

fn set_enabled(value: bool) {
    ENGINE_ENABLED.store(value, Ordering::Relaxed);
    if let Ok(mut state) = hook_state().lock() {
        state.word.clear();
    }
    let window = APP_WINDOW.load(Ordering::Relaxed) as HWND;
    if !window.is_null() {
        unsafe {
            PostMessageW(window, WM_REFRESH_STATE, 0, 0);
        }
    }
}

fn toggle_enabled() {
    set_enabled(!ENGINE_ENABLED.load(Ordering::Relaxed));
}

fn modifier_is_down(virtual_key: u16) -> bool {
    unsafe { (GetAsyncKeyState(virtual_key as i32) as u16 & 0x8000) != 0 }
}

fn key_character(info: &KBDLLHOOKSTRUCT, foreground: HWND) -> Option<char> {
    let mut keyboard_state = [0u8; 256];
    if unsafe { GetKeyboardState(keyboard_state.as_mut_ptr()) } == 0 {
        return None;
    }

    let thread_id = unsafe { GetWindowThreadProcessId(foreground, null_mut()) };
    let keyboard_layout = unsafe { GetKeyboardLayout(thread_id) };
    let mut output = [0u16; 8];
    let count = unsafe {
        ToUnicodeEx(
            info.vkCode,
            info.scanCode,
            keyboard_state.as_ptr(),
            output.as_mut_ptr(),
            output.len() as i32,
            0,
            keyboard_layout,
        )
    };

    if count != 1 {
        return None;
    }

    char::from_u32(output[0] as u32).filter(char::is_ascii)
}

fn push_keyboard_input(inputs: &mut Vec<INPUT>, virtual_key: u16, scan: u16, flags: u32) {
    inputs.push(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: virtual_key,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    });
}

fn send_replacement(word: &str, replacement: &str, replay: Option<ReplayKey>) -> bool {
    let mut inputs = Vec::new();

    for _ in 0..word.encode_utf16().count() {
        push_keyboard_input(&mut inputs, VK_BACK, 0, 0);
        push_keyboard_input(&mut inputs, VK_BACK, 0, KEYEVENTF_KEYUP);
    }

    for unit in replacement.encode_utf16() {
        push_keyboard_input(&mut inputs, 0, unit, KEYEVENTF_UNICODE);
        push_keyboard_input(&mut inputs, 0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP);
    }

    match replay {
        Some(ReplayKey::Virtual(virtual_key)) => {
            push_keyboard_input(&mut inputs, virtual_key, 0, 0);
            push_keyboard_input(&mut inputs, virtual_key, 0, KEYEVENTF_KEYUP);
        }
        Some(ReplayKey::Character(character)) => {
            let mut encoded = [0u16; 2];
            for &unit in character.encode_utf16(&mut encoded).iter() {
                push_keyboard_input(&mut inputs, 0, unit, KEYEVENTF_UNICODE);
                push_keyboard_input(&mut inputs, 0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP);
            }
        }
        None => {}
    }

    if inputs.is_empty() {
        return false;
    }

    let expected = inputs.len() as u32;
    unsafe { SendInput(expected, inputs.as_ptr(), size_of::<INPUT>() as i32) == expected }
}

fn commit_word(state: &mut HookState, replay: Option<ReplayKey>) -> bool {
    if state.word.is_empty() {
        return false;
    }

    let word = std::mem::take(&mut state.word);
    let Some(replacement) = transliterate_word(&word) else {
        return false;
    };

    send_replacement(&word, &replacement, replay)
}

fn clear_word() {
    if let Ok(mut state) = hook_state().lock() {
        state.word.clear();
    }
}

fn keyboard_event(info: &KBDLLHOOKSTRUCT) -> bool {
    if info.flags & LLKHF_INJECTED != 0 {
        return false;
    }

    let virtual_key = info.vkCode as u16;
    if info.flags & LLKHF_UP != 0 {
        if virtual_key == VK_B_CODE {
            HOTKEY_HELD.store(false, Ordering::Relaxed);
        }
        return false;
    }

    let control = modifier_is_down(VK_CONTROL);
    let alt = modifier_is_down(VK_MENU);
    let windows_key = modifier_is_down(VK_LWIN) || modifier_is_down(VK_RWIN);

    if control && alt && virtual_key == VK_B_CODE {
        if !HOTKEY_HELD.swap(true, Ordering::Relaxed) {
            toggle_enabled();
        }
        return true;
    }

    if control || alt || windows_key {
        clear_word();
        return false;
    }

    if !ENGINE_ENABLED.load(Ordering::Relaxed) {
        clear_word();
        return false;
    }

    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_null() {
        clear_word();
        return false;
    }

    let mut process_id = 0u32;
    unsafe {
        GetWindowThreadProcessId(foreground, &mut process_id);
    }
    if process_id == unsafe { GetCurrentProcessId() } {
        clear_word();
        return false;
    }

    let mut state = match hook_state().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    if state.foreground_window != foreground as isize {
        state.word.clear();
        state.foreground_window = foreground as isize;
    }

    if virtual_key == VK_BACK {
        state.word.pop();
        return false;
    }

    if virtual_key == VK_ESCAPE_CODE {
        state.word.clear();
        return false;
    }

    if virtual_key == VK_SPACE {
        return commit_word(&mut state, Some(ReplayKey::Virtual(VK_SPACE)));
    }

    if virtual_key == VK_RETURN {
        return commit_word(&mut state, Some(ReplayKey::Virtual(VK_RETURN)));
    }

    if virtual_key == VK_TAB {
        return commit_word(&mut state, Some(ReplayKey::Virtual(VK_TAB)));
    }

    let Some(character) = key_character(info, foreground) else {
        if matches!(virtual_key, 0x21..=0x28 | 0x2D | 0x2E) {
            state.word.clear();
        }
        return false;
    };

    if character.is_ascii_alphabetic() {
        if state.word.len() < 48 {
            state.word.push(character);
        } else {
            state.word.clear();
        }
        return false;
    }

    if character.is_ascii_digit() {
        let _ = commit_word(&mut state, None);
        return false;
    }

    if character.is_ascii_punctuation() {
        return commit_word(&mut state, Some(ReplayKey::Character(character)));
    }

    state.word.clear();
    false
}

unsafe extern "system" fn keyboard_hook(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code >= 0
        && matches!(
            w_param as u32,
            WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP
        )
        && l_param != 0
    {
        let info = unsafe { &*(l_param as *const KBDLLHOOKSTRUCT) };
        if matches!(w_param as u32, WM_KEYDOWN | WM_SYSKEYDOWN) && keyboard_event(info) {
            return 1;
        }
        if matches!(w_param as u32, WM_KEYUP | WM_SYSKEYUP) {
            let _ = keyboard_event(info);
        }
    }

    unsafe { CallNextHookEx(null_mut(), code, w_param, l_param) }
}

unsafe extern "system" fn mouse_hook(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code >= 0
        && matches!(
            w_param as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        )
        && l_param != 0
    {
        let info = unsafe { &*(l_param as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0 {
            clear_word();
        }
    }

    unsafe { CallNextHookEx(null_mut(), code, w_param, l_param) }
}

unsafe fn create_child_controls(window: HWND, instance: HINSTANCE) {
    let static_class = wide("STATIC");
    let status_text = wide(enabled_message());
    let button_class = wide("BUTTON");
    let button_text = wide("বাংলা মোড বন্ধ করুন");

    let status = unsafe {
        CreateWindowExW(
            0,
            static_class.as_ptr(),
            status_text.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            24,
            28,
            390,
            52,
            window,
            null_mut(),
            instance,
            null(),
        )
    };
    STATUS_CONTROL.store(status as isize, Ordering::Relaxed);

    let button = unsafe {
        CreateWindowExW(
            0,
            button_class.as_ptr(),
            button_text.as_ptr(),
            WS_CHILD
                | WS_VISIBLE
                | WS_TABSTOP
                | (windows_sys::Win32::UI::WindowsAndMessaging::BS_PUSHBUTTON as u32),
            24,
            100,
            210,
            36,
            window,
            TOGGLE_BUTTON_ID as isize as windows_sys::Win32::UI::WindowsAndMessaging::HMENU,
            instance,
            null(),
        )
    };
    TOGGLE_CONTROL.store(button as isize, Ordering::Relaxed);

    let help_text = wide("Ctrl+Alt+B: বাংলা চালু/বন্ধ   |   বন্ধ করতে এই উইন্ডোটি Close করুন");
    unsafe {
        CreateWindowExW(
            0,
            static_class.as_ptr(),
            help_text.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            24,
            152,
            390,
            32,
            window,
            null_mut(),
            instance,
            null(),
        );
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match message {
        WM_CREATE => {
            let instance = unsafe { GetModuleHandleW(null()) };
            unsafe {
                create_child_controls(window, instance);
            }
            0
        }
        WM_COMMAND if (w_param as u32 & 0xFFFF) as usize == TOGGLE_BUTTON_ID => {
            toggle_enabled();
            unsafe {
                refresh_controls();
            }
            0
        }
        WM_REFRESH_STATE => {
            unsafe {
                refresh_controls();
            }
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(window);
            }
            0
        }
        WM_DESTROY => {
            APP_WINDOW.store(0, Ordering::Relaxed);
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(window, message, w_param, l_param) },
    }
}

pub fn run() -> Result<(), String> {
    unsafe {
        let instance = GetModuleHandleW(null());
        if instance.is_null() {
            return Err("Windows could not resolve the application module handle.".to_owned());
        }

        let class_name = wide(WINDOW_CLASS);
        let window_title = wide(WINDOW_TITLE);
        let window_class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };

        if RegisterClassW(&window_class) == 0 {
            return Err("Unable to register the Suborno application window.".to_owned());
        }

        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            470,
            250,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );

        if window.is_null() {
            return Err("Unable to create the Suborno application window.".to_owned());
        }

        APP_WINDOW.store(window as isize, Ordering::Relaxed);

        let keyboard_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), instance, 0);
        if keyboard_hook.is_null() {
            DestroyWindow(window);
            return Err("Unable to install the Windows keyboard hook.".to_owned());
        }

        let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), instance, 0);
        if mouse_hook.is_null() {
            UnhookWindowsHookEx(keyboard_hook);
            DestroyWindow(window);
            return Err("Unable to install the Windows mouse hook.".to_owned());
        }

        ShowWindow(window, SW_SHOW);
        UpdateWindow(window);

        let mut message = MSG::default();
        loop {
            let result = GetMessageW(&mut message, null_mut(), 0, 0);
            if result == 0 {
                break;
            }
            if result == -1 {
                UnhookWindowsHookEx(mouse_hook);
                UnhookWindowsHookEx(keyboard_hook);
                return Err("The Windows message loop failed.".to_owned());
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        UnhookWindowsHookEx(mouse_hook);
        UnhookWindowsHookEx(keyboard_hook);
        Ok(())
    }
}

pub fn show_error(error: &str) {
    let message = wide(error);
    let title = wide("Suborno");
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
            null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
        );
    }
}
