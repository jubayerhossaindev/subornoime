#![allow(non_snake_case)]

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::c_void,
    fs::{self, OpenOptions},
    io::Write,
    mem::ManuallyDrop,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    ptr::{null, null_mut},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

use windows::Win32::{
    Foundation::{E_FAIL, E_NOINTERFACE, E_NOTIMPL, E_POINTER, HWND, POINT, RECT, S_FALSE, S_OK},
    System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize, FORMATETC, IClassFactory, IDataObject,
    },
    UI::Input::KeyboardAndMouse::{
        GetKeyState, SetFocus, VK_BACK, VK_CAPITAL, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_LMENU,
        VK_LWIN, VK_MENU, VK_NUMLOCK, VK_OEM_1, VK_OEM_2, VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6,
        VK_OEM_7, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD, VK_OEM_PLUS, VK_RETURN, VK_RWIN,
        VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
    },
    UI::TextServices::{
        CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, CLSID_TF_ThreadMgr,
        GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_UIELEMENTENABLED, ITextStoreACP,
        ITextStoreACP_Impl, ITextStoreACPSink, ITfCategoryMgr, ITfComposition, ITfCompositionSink,
        ITfCompositionSink_Impl, ITfContext, ITfContextComposition, ITfEditSession,
        ITfEditSession_Impl, ITfInputProcessorProfiles, ITfInsertAtSelection, ITfKeyEventSink,
        ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfTextInputProcessor, ITfTextInputProcessor_Impl,
        TEXT_STORE_LOCK_FLAGS, TF_AE_END, TF_ANCHOR_END, TF_CONTEXT_EDIT_CONTEXT_FLAGS,
        TF_DEFAULT_SELECTION, TF_E_INVALIDPOS, TF_E_LOCKED, TF_E_NOLOCK, TF_ES_ASYNC,
        TF_ES_READWRITE, TF_ES_SYNC, TF_IAS_NOQUERY, TF_MOD_ALT, TF_MOD_CONTROL, TF_PRESERVEDKEY,
        TF_SELECTION, TF_SELECTIONSTYLE, TS_AE_END, TS_LF_READ, TS_LF_READWRITE, TS_RT_PLAIN,
        TS_RUNINFO, TS_SELECTION_ACP, TS_SS_NOHIDDENTEXT, TS_STATUS, TS_TEXTCHANGE,
    },
    UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetClientRect, GetWindowRect, SW_SHOW, SetForegroundWindow,
        ShowWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    },
};
use windows::core::{
    BOOL, Error, GUID, HRESULT, IUnknown, Interface, PCWSTR, PWSTR, Ref, Result, implement,
};

use windows_core::IUnknownImpl;

use crate::session::{InputSession, InputStatus};

pub const LANGUAGE_ID_BENGALI_BANGLADESH: u16 = 0x0845;
pub const CLSID_SUBORNO_TEXT_SERVICE: GUID =
    GUID::from_u128(0xe1cc38e7_f986_4371_ba1d_a527ca600677);
pub const GUID_SUBORNO_BENGALI_PROFILE: GUID =
    GUID::from_u128(0x4b3e70d4_ed21_4c03_a909_920d404df6ef);
const GUID_PRESERVED_KEY_TOGGLE: GUID = GUID::from_u128(0x2b77aaf0_7686_4c5e_93a8_4e12b4e4f100);

static LIVE_COM_OBJECTS: AtomicUsize = AtomicUsize::new(0);
static SERVER_LOCKS: AtomicUsize = AtomicUsize::new(0);

fn tsf_self_test_trace_paths() -> (PathBuf, PathBuf) {
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let directory = root.join("Suborno").join("Logs");
    (
        directory.join("tsf-self-test.enabled"),
        directory.join("tsf-self-test.log"),
    )
}

struct TsfSelfTestTrace {
    enabled_marker: PathBuf,
    log_file: PathBuf,
}

impl TsfSelfTestTrace {
    fn begin() -> Result<Self> {
        let (enabled_marker, log_file) = tsf_self_test_trace_paths();
        let directory = log_file.parent().ok_or_else(|| Error::from(E_FAIL))?;
        fs::create_dir_all(directory).map_err(|error| {
            eprintln!("TSF_SELF_TEST: cannot create diagnostic directory: {error}");
            Error::from(E_FAIL)
        })?;
        fs::write(&log_file, b"").map_err(|error| {
            eprintln!("TSF_SELF_TEST: cannot reset diagnostic log: {error}");
            Error::from(E_FAIL)
        })?;
        fs::write(&enabled_marker, format!("pid={}\\n", std::process::id())).map_err(|error| {
            eprintln!("TSF_SELF_TEST: cannot enable cross-process tracing: {error}");
            Error::from(E_FAIL)
        })?;
        Ok(Self {
            enabled_marker,
            log_file,
        })
    }

    fn read(&self) -> String {
        fs::read_to_string(&self.log_file)
            .unwrap_or_else(|error| format!("Unable to read TSF trace log: {error}"))
    }
}

impl Drop for TsfSelfTestTrace {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.enabled_marker);
    }
}

fn trace_tsf_key_event(method: &str, key: u32, detail: &str) {
    let (enabled_marker, log_file) = tsf_self_test_trace_paths();
    if !enabled_marker.exists() {
        return;
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_file) else {
        return;
    };
    let _ = writeln!(
        file,
        "pid={} {method} key=0x{key:02X} {detail}",
        std::process::id()
    );
}

#[derive(Default)]
struct TestTextStoreState {
    window: HWND,
    text: Vec<u16>,
    selection_start: i32,
    selection_end: i32,
    lock_flags: u32,
    sink: Option<ITextStoreACPSink>,
}

#[implement(ITextStoreACP)]
struct TestTextStore {
    state: Rc<RefCell<TestTextStoreState>>,
}

impl TestTextStore {
    fn has_read_lock(&self) -> Result<()> {
        let state = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        if state.lock_flags & TS_LF_READ.0 == 0 {
            return Err(TF_E_NOLOCK.into());
        }
        Ok(())
    }

    fn has_write_lock(&self) -> Result<()> {
        let state = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        if state.lock_flags & TS_LF_READWRITE.0 != TS_LF_READWRITE.0 {
            return Err(TF_E_NOLOCK.into());
        }
        Ok(())
    }

    fn replace_text(&self, start: i32, end: i32, replacement: &[u16]) -> Result<TS_TEXTCHANGE> {
        self.has_write_lock()?;
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        let length = state.text.len() as i32;
        if start < 0 || end < start || end > length {
            return Err(TF_E_INVALIDPOS.into());
        }

        state
            .text
            .splice(start as usize..end as usize, replacement.iter().copied());
        let new_end = start + replacement.len() as i32;
        state.selection_start = new_end;
        state.selection_end = new_end;
        Ok(TS_TEXTCHANGE {
            acpStart: start,
            acpOldEnd: end,
            acpNewEnd: new_end,
        })
    }
}

impl ITextStoreACP_Impl for TestTextStore_Impl {
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<'_, IUnknown>, _dwmask: u32) -> Result<()> {
        eprintln!("TSF_TEST_STORE: AdviseSink entered");
        if riid.is_null() {
            eprintln!("TSF_TEST_STORE: AdviseSink received a null IID");
            return Err(E_POINTER.into());
        }
        let requested_iid = unsafe { *riid };
        if requested_iid != ITextStoreACPSink::IID {
            eprintln!(
                "TSF_TEST_STORE: AdviseSink unexpected IID={requested_iid:?}; expected={:?}",
                ITextStoreACPSink::IID
            );
            return Err(E_NOINTERFACE.into());
        }
        let unknown = punk.as_ref().ok_or_else(|| {
            eprintln!("TSF_TEST_STORE: AdviseSink received a null sink pointer");
            Error::from(E_POINTER)
        })?;
        let sink: ITextStoreACPSink = unknown.cast().map_err(|error| {
            eprintln!("TSF_TEST_STORE: cannot cast advised sink to ITextStoreACPSink: {error:?}");
            error
        })?;
        self.state
            .try_borrow_mut()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .sink = Some(sink);
        eprintln!("TSF_TEST_STORE: AdviseSink completed");
        Ok(())
    }

    fn UnadviseSink(&self, _punk: Ref<'_, IUnknown>) -> Result<()> {
        self.state
            .try_borrow_mut()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .sink = None;
        Ok(())
    }

    fn RequestLock(&self, dwlockflags: u32) -> Result<HRESULT> {
        let sink = {
            let mut state = self
                .state
                .try_borrow_mut()
                .map_err(|_| Error::from(TF_E_LOCKED))?;
            if state.lock_flags != 0 {
                return Err(TF_E_LOCKED.into());
            }
            state.lock_flags = dwlockflags;
            state.sink.clone().ok_or_else(|| Error::from(TF_E_NOLOCK))?
        };

        let granted = unsafe { sink.OnLockGranted(TEXT_STORE_LOCK_FLAGS(dwlockflags)) };
        self.state
            .try_borrow_mut()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .lock_flags = 0;
        granted?;
        Ok(S_OK)
    }

    fn GetStatus(&self) -> Result<TS_STATUS> {
        Ok(TS_STATUS {
            dwDynamicFlags: 0,
            dwStaticFlags: TS_SS_NOHIDDENTEXT,
        })
    }

    fn QueryInsert(
        &self,
        acpteststart: i32,
        acptestend: i32,
        cch: u32,
        pacpresultstart: *mut i32,
        pacpresultend: *mut i32,
    ) -> Result<()> {
        if pacpresultstart.is_null() || pacpresultend.is_null() {
            return Err(E_POINTER.into());
        }
        let length = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .text
            .len() as i32;
        if acpteststart < 0 || acptestend < acpteststart || acptestend > length {
            return Err(TF_E_INVALIDPOS.into());
        }
        unsafe {
            *pacpresultstart = acpteststart;
            *pacpresultend = acpteststart.saturating_add(cch as i32);
        }
        Ok(())
    }

    fn GetSelection(
        &self,
        ulindex: u32,
        ulcount: u32,
        pselection: *mut TS_SELECTION_ACP,
        pcfetched: *mut u32,
    ) -> Result<()> {
        self.has_read_lock()?;
        if pselection.is_null() || pcfetched.is_null() {
            return Err(E_POINTER.into());
        }
        if ulcount == 0 || (ulindex != u32::MAX && ulindex != 0) {
            unsafe {
                *pcfetched = 0;
            }
            return Ok(());
        }
        let state = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        unsafe {
            *pselection = TS_SELECTION_ACP {
                acpStart: state.selection_start,
                acpEnd: state.selection_end,
                style: windows::Win32::UI::TextServices::TS_SELECTIONSTYLE {
                    ase: TS_AE_END,
                    fInterimChar: BOOL(0),
                },
            };
            *pcfetched = 1;
        }
        Ok(())
    }

    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ACP) -> Result<()> {
        self.has_write_lock()?;
        if ulcount != 1 || pselection.is_null() {
            return Err(E_POINTER.into());
        }
        let selection = unsafe { *pselection };
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        let length = state.text.len() as i32;
        if selection.acpStart < 0
            || selection.acpEnd < selection.acpStart
            || selection.acpEnd > length
        {
            return Err(TF_E_INVALIDPOS.into());
        }
        state.selection_start = selection.acpStart;
        state.selection_end = selection.acpEnd;
        Ok(())
    }

    fn GetText(
        &self,
        acpstart: i32,
        acpend: i32,
        pchplain: PWSTR,
        cchplainreq: u32,
        pcchplainret: *mut u32,
        prgruninfo: *mut TS_RUNINFO,
        cruninforeq: u32,
        pcruninforet: *mut u32,
        pacpnext: *mut i32,
    ) -> Result<()> {
        self.has_read_lock()?;
        if pcchplainret.is_null() || pcruninforet.is_null() || pacpnext.is_null() {
            return Err(E_POINTER.into());
        }
        if cchplainreq > 0 && pchplain.0.is_null() {
            return Err(E_POINTER.into());
        }
        if cruninforeq > 0 && prgruninfo.is_null() {
            return Err(E_POINTER.into());
        }

        let state = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?;
        let text_length = state.text.len() as i32;
        let end = if acpend == -1 { text_length } else { acpend };
        if acpstart < 0 || end < acpstart || end > text_length {
            return Err(TF_E_INVALIDPOS.into());
        }

        let requested_count = (end - acpstart) as usize;
        let copied_count = requested_count.min(cchplainreq as usize);
        if copied_count > 0 {
            let source = &state.text[acpstart as usize..acpstart as usize + copied_count];
            let destination = unsafe { std::slice::from_raw_parts_mut(pchplain.0, copied_count) };
            destination.copy_from_slice(source);
        }

        unsafe {
            *pcchplainret = copied_count as u32;
            *pacpnext = acpstart + copied_count as i32;
            *pcruninforet = 0;
            if copied_count > 0 && cruninforeq > 0 {
                *prgruninfo = TS_RUNINFO {
                    uCount: copied_count as u32,
                    r#type: TS_RT_PLAIN,
                };
                *pcruninforet = 1;
            }
        }
        Ok(())
    }

    fn SetText(
        &self,
        _dwflags: u32,
        acpstart: i32,
        acpend: i32,
        pchtext: &PCWSTR,
        cch: u32,
    ) -> Result<TS_TEXTCHANGE> {
        if pchtext.0.is_null() && cch > 0 {
            return Err(E_POINTER.into());
        }
        let text = if cch == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(pchtext.0, cch as usize) }
        };
        self.replace_text(acpstart, acpend, text)
    }

    fn GetFormattedText(&self, _acpstart: i32, _acpend: i32) -> Result<IDataObject> {
        Err(E_NOTIMPL.into())
    }

    fn GetEmbedded(
        &self,
        _acppos: i32,
        _rguidservice: *const GUID,
        _riid: *const GUID,
    ) -> Result<IUnknown> {
        Err(E_NOTIMPL.into())
    }

    fn QueryInsertEmbedded(
        &self,
        _pguidservice: *const GUID,
        _pformatetc: *const FORMATETC,
    ) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn InsertEmbedded(
        &self,
        _dwflags: u32,
        _acpstart: i32,
        _acpend: i32,
        _pdataobject: Ref<'_, IDataObject>,
    ) -> Result<TS_TEXTCHANGE> {
        Err(E_NOTIMPL.into())
    }

    fn InsertTextAtSelection(
        &self,
        _dwflags: u32,
        pchtext: &PCWSTR,
        cch: u32,
        pacpstart: *mut i32,
        pacpend: *mut i32,
        pchange: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        if pchtext.0.is_null() && cch > 0 {
            return Err(E_POINTER.into());
        }
        let text = if cch == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(pchtext.0, cch as usize) }
        };
        let (start, end) = {
            let state = self
                .state
                .try_borrow()
                .map_err(|_| Error::from(TF_E_LOCKED))?;
            (state.selection_start, state.selection_end)
        };
        let change = self.replace_text(start, end, text)?;
        unsafe {
            if !pacpstart.is_null() {
                *pacpstart = change.acpStart;
            }
            if !pacpend.is_null() {
                *pacpend = change.acpNewEnd;
            }
            if !pchange.is_null() {
                *pchange = change;
            }
        }
        Ok(())
    }

    fn InsertEmbeddedAtSelection(
        &self,
        _dwflags: u32,
        _pdataobject: Ref<'_, IDataObject>,
        _pacpstart: *mut i32,
        _pacpend: *mut i32,
        _pchange: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn RequestSupportedAttrs(
        &self,
        _dwflags: u32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
    ) -> Result<()> {
        Ok(())
    }

    fn RequestAttrsAtPosition(
        &self,
        _acppos: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
    ) -> Result<()> {
        Ok(())
    }

    fn RequestAttrsTransitioningAtPosition(
        &self,
        _acppos: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
    ) -> Result<()> {
        Ok(())
    }

    fn FindNextAttrTransition(
        &self,
        _acpstart: i32,
        acphalt: i32,
        _cfilterattrs: u32,
        _pafilterattrs: *const GUID,
        _dwflags: u32,
        pacpnext: *mut i32,
        pffound: *mut BOOL,
        plfoundoffset: *mut i32,
    ) -> Result<()> {
        if pacpnext.is_null() || pffound.is_null() || plfoundoffset.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *pacpnext = acphalt;
            *pffound = BOOL(0);
            *plfoundoffset = 0;
        }
        Ok(())
    }

    fn RetrieveRequestedAttrs(
        &self,
        _ulcount: u32,
        _paattrvals: *mut windows::Win32::UI::TextServices::TS_ATTRVAL,
        pcfetched: *mut u32,
    ) -> Result<()> {
        if pcfetched.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *pcfetched = 0;
        }
        Ok(())
    }

    fn GetEndACP(&self) -> Result<i32> {
        self.has_read_lock()?;
        Ok(self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .text
            .len() as i32)
    }

    fn GetActiveView(&self) -> Result<u32> {
        Ok(1)
    }

    fn GetACPFromPoint(&self, _vcview: u32, _ptscreen: *const POINT, _dwflags: u32) -> Result<i32> {
        Err(TF_E_INVALIDPOS.into())
    }

    fn GetTextExt(
        &self,
        _vcview: u32,
        _acpstart: i32,
        _acpend: i32,
        prc: *mut RECT,
        pfclipped: *mut BOOL,
    ) -> Result<()> {
        if prc.is_null() || pfclipped.is_null() {
            return Err(E_POINTER.into());
        }
        let window = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .window;
        let mut rect = RECT::default();
        unsafe {
            GetClientRect(window, &mut rect)?;
            *prc = rect;
            *pfclipped = BOOL(0);
        }
        Ok(())
    }

    fn GetScreenExt(&self, _vcview: u32) -> Result<RECT> {
        let window = self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .window;
        let mut rect = RECT::default();
        unsafe {
            GetWindowRect(window, &mut rect)?;
        }
        Ok(rect)
    }

    fn GetWnd(&self, _vcview: u32) -> Result<HWND> {
        Ok(self
            .state
            .try_borrow()
            .map_err(|_| Error::from(TF_E_LOCKED))?
            .window)
    }
}

struct ModuleObject;

impl ModuleObject {
    fn new() -> Self {
        LIVE_COM_OBJECTS.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for ModuleObject {
    fn drop(&mut self) {
        LIVE_COM_OBJECTS.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Default)]
struct ContextState {
    input_session: InputSession,
    composition: Option<ITfComposition>,
}

#[derive(Default)]
struct ServiceState {
    enabled: bool,
    contexts: HashMap<usize, ContextState>,
}

fn context_id(context: &ITfContext) -> usize {
    context.as_raw() as usize
}

fn is_modifier_key(key: u32) -> bool {
    matches!(
        key,
        value if value == VK_SHIFT.0 as u32
            || value == VK_CONTROL.0 as u32
            || value == VK_MENU.0 as u32
            || value == VK_LMENU.0 as u32
            || value == VK_LWIN.0 as u32
            || value == VK_RWIN.0 as u32
    )
}

fn modifier_chord_is_down() -> bool {
    unsafe {
        GetKeyState(VK_CONTROL.0 as i32) < 0
            || GetKeyState(VK_MENU.0 as i32) < 0
            || GetKeyState(VK_LWIN.0 as i32) < 0
            || GetKeyState(VK_RWIN.0 as i32) < 0
    }
}

fn ascii_from_virtual_key(key: u32) -> Option<char> {
    let (shift_down, caps_lock_on, num_lock_on) = unsafe {
        (
            GetKeyState(VK_SHIFT.0 as i32) < 0,
            (GetKeyState(VK_CAPITAL.0 as i32) as u16 & 1) != 0,
            (GetKeyState(VK_NUMLOCK.0 as i32) as u16 & 1) != 0,
        )
    };
    ascii_with_modifiers(key, shift_down, caps_lock_on, num_lock_on)
}

fn ascii_with_modifiers(
    key: u32,
    shift_down: bool,
    caps_lock_on: bool,
    num_lock_on: bool,
) -> Option<char> {
    if (b'A' as u32..=b'Z' as u32).contains(&key) {
        let character = char::from_u32(key)?;
        return Some(if shift_down ^ caps_lock_on {
            character.to_ascii_uppercase()
        } else {
            character.to_ascii_lowercase()
        });
    }
    if (b'0' as u32..=b'9' as u32).contains(&key) {
        const UNSHIFTED: &[u8; 10] = b"0123456789";
        const SHIFTED: &[u8; 10] = b")!@#$%^&*(";
        let index = (key - b'0' as u32) as usize;
        return Some(if shift_down {
            SHIFTED[index]
        } else {
            UNSHIFTED[index]
        } as char);
    }

    // VK_NUMPAD0..VK_NUMPAD9 are 0x60..=0x69. Without NumLock these keys
    // are navigation commands and remain available to the host application.
    if (0x60..=0x69).contains(&key) {
        if !num_lock_on {
            return None;
        }
        return char::from_u32(b'0' as u32 + (key - 0x60));
    }

    Some(match key {
        value if value == VK_OEM_1.0 as u32 => {
            if shift_down {
                ':'
            } else {
                ';'
            }
        }
        value if value == VK_OEM_PLUS.0 as u32 => {
            if shift_down {
                '+'
            } else {
                '='
            }
        }
        value if value == VK_OEM_COMMA.0 as u32 => {
            if shift_down {
                '<'
            } else {
                ','
            }
        }
        value if value == VK_OEM_MINUS.0 as u32 => {
            if shift_down {
                '_'
            } else {
                '-'
            }
        }
        value if value == VK_OEM_PERIOD.0 as u32 => {
            if shift_down {
                '>'
            } else {
                '.'
            }
        }
        value if value == VK_OEM_2.0 as u32 => {
            if shift_down {
                '?'
            } else {
                '/'
            }
        }
        value if value == VK_OEM_3.0 as u32 => {
            if shift_down {
                '~'
            } else {
                '`'
            }
        }
        value if value == VK_OEM_4.0 as u32 => {
            if shift_down {
                '{'
            } else {
                '['
            }
        }
        value if value == VK_OEM_5.0 as u32 => {
            if shift_down {
                '|'
            } else {
                '\\'
            }
        }
        value if value == VK_OEM_6.0 as u32 => {
            if shift_down {
                '}'
            } else {
                ']'
            }
        }
        value if value == VK_OEM_7.0 as u32 => {
            if shift_down {
                '"'
            } else {
                '\''
            }
        }
        _ => return None,
    })
}

fn is_text_key(key: u32) -> bool {
    ascii_from_virtual_key(key).is_some()
}

fn key_repeat_count(lparam: isize) -> usize {
    let count = (lparam as u32 & 0xFFFF) as usize;
    if count == 0 { 1 } else { count }
}

fn utf16(value: &str) -> Vec<u16> {
    value.encode_utf16().collect()
}

fn request_edit_session(
    context: &ITfContext,
    client_id: u32,
    session: &ITfEditSession,
    allow_async_fallback: bool,
) -> Result<()> {
    let sync_flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS = TF_ES_SYNC | TF_ES_READWRITE;
    let sync_result = unsafe { context.RequestEditSession(client_id, session, sync_flags)? };
    if sync_result.0 >= 0 {
        return Ok(());
    }
    if !allow_async_fallback {
        return Err(sync_result.into());
    }

    let async_flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS = TF_ES_ASYNC | TF_ES_READWRITE;
    let async_result = unsafe { context.RequestEditSession(client_id, session, async_flags)? };
    if async_result.0 >= 0 {
        Ok(())
    } else {
        Err(sync_result.into())
    }
}

fn set_composition_text(
    edit_cookie: u32,
    context: &ITfContext,
    composition: &ITfComposition,
    text: &str,
) -> Result<()> {
    let range = unsafe { composition.GetRange()? };
    let text_units = utf16(text);
    unsafe {
        range.SetText(edit_cookie, 0, &text_units)?;
        range.Collapse(edit_cookie, TF_ANCHOR_END)?;
    }

    let mut selection = TF_SELECTION {
        range: ManuallyDrop::new(Some(range.clone())),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_END,
            fInterimChar: BOOL(0),
        },
    };
    let result = unsafe { context.SetSelection(edit_cookie, std::slice::from_ref(&selection)) };
    unsafe {
        ManuallyDrop::drop(&mut selection.range);
    }
    result
}

enum EditAction {
    Update(String),
    Finish(String),
    Cancel,
}

#[implement(ITfEditSession)]
struct TextEditSession {
    _module_object: ModuleObject,
    context: ITfContext,
    context_id: usize,
    state: Rc<RefCell<ServiceState>>,
    action: EditAction,
}

impl ITfEditSession_Impl for TextEditSession_Impl {
    fn DoEditSession(&self, edit_cookie: u32) -> Result<()> {
        catch_com(|| {
            let current = self
                .state
                .try_borrow()
                .map_err(|_| Error::from(E_FAIL))?
                .contexts
                .get(&self.context_id)
                .and_then(|state| state.composition.clone());

            match &self.action {
                EditAction::Update(preedit) => {
                    let composition = match current {
                        Some(composition) => composition,
                        None => {
                            let mut selection = TF_SELECTION::default();
                            let mut fetched = 0u32;
                            unsafe {
                                self.context.GetSelection(
                                    edit_cookie,
                                    TF_DEFAULT_SELECTION,
                                    std::slice::from_mut(&mut selection),
                                    &mut fetched,
                                )?;
                            }
                            if fetched != 1 {
                                return Err(E_FAIL.into());
                            }
                            let range = unsafe { ManuallyDrop::take(&mut selection.range) }
                                .ok_or_else(|| Error::from(E_FAIL))?;
                            let context_composition: ITfContextComposition = self.context.cast()?;
                            let sink: ITfCompositionSink = CompositionSink {
                                _module_object: ModuleObject::new(),
                                state: self.state.clone(),
                                context_id: self.context_id,
                            }
                            .into();
                            let composition = unsafe {
                                context_composition.StartComposition(edit_cookie, &range, &sink)?
                            };
                            self.state
                                .try_borrow_mut()
                                .map_err(|_| Error::from(E_FAIL))?
                                .contexts
                                .entry(self.context_id)
                                .or_default()
                                .composition = Some(composition.clone());
                            composition
                        }
                    };
                    set_composition_text(edit_cookie, &self.context, &composition, preedit)?;
                }
                EditAction::Finish(committed) => {
                    if let Some(composition) = current {
                        set_composition_text(edit_cookie, &self.context, &composition, committed)?;
                        unsafe {
                            composition.EndComposition(edit_cookie)?;
                        }
                    } else if !committed.is_empty() {
                        let insertion: ITfInsertAtSelection = self.context.cast()?;
                        let text_units = utf16(committed);
                        unsafe {
                            insertion.InsertTextAtSelection(
                                edit_cookie,
                                TF_IAS_NOQUERY,
                                &text_units,
                            )?;
                        }
                    }
                    let mut state = self
                        .state
                        .try_borrow_mut()
                        .map_err(|_| Error::from(E_FAIL))?;
                    let context = state.contexts.entry(self.context_id).or_default();
                    context.input_session.reset();
                    context.composition = None;
                }
                EditAction::Cancel => {
                    if let Some(composition) = current {
                        set_composition_text(edit_cookie, &self.context, &composition, "")?;
                        unsafe {
                            composition.EndComposition(edit_cookie)?;
                        }
                    }
                    let mut state = self
                        .state
                        .try_borrow_mut()
                        .map_err(|_| Error::from(E_FAIL))?;
                    let context = state.contexts.entry(self.context_id).or_default();
                    context.input_session.reset();
                    context.composition = None;
                }
            }
            Ok(())
        })
    }
}

#[implement(ITfCompositionSink)]
struct CompositionSink {
    _module_object: ModuleObject,
    state: Rc<RefCell<ServiceState>>,
    context_id: usize,
}

impl ITfCompositionSink_Impl for CompositionSink_Impl {
    fn OnCompositionTerminated(
        &self,
        _edit_cookie: u32,
        _composition: Ref<'_, ITfComposition>,
    ) -> Result<()> {
        catch_com(|| {
            if let Ok(mut state) = self.state.try_borrow_mut()
                && let Some(context) = state.contexts.get_mut(&self.context_id)
            {
                context.input_session.reset();
                context.composition = None;
            }
            Ok(())
        })
    }
}

#[implement(ITfTextInputProcessor, ITfKeyEventSink)]
struct SubornoTextService {
    _module_object: ModuleObject,
    client_id: Cell<u32>,
    keystroke_manager: RefCell<Option<ITfKeystrokeMgr>>,
    state: Rc<RefCell<ServiceState>>,
}

impl SubornoTextService {
    fn new() -> Self {
        Self {
            _module_object: ModuleObject::new(),
            client_id: Cell::new(0),
            keystroke_manager: RefCell::new(None),
            state: Rc::new(RefCell::new(ServiceState {
                enabled: true,
                contexts: HashMap::new(),
            })),
        }
    }

    fn request_action(
        &self,
        context: &ITfContext,
        context_id: usize,
        action: EditAction,
    ) -> Result<()> {
        let session: ITfEditSession = TextEditSession {
            _module_object: ModuleObject::new(),
            context: context.clone(),
            context_id,
            state: self.state.clone(),
            action,
        }
        .into();
        request_edit_session(context, self.client_id.get(), &session, true)
    }
}

impl ITfTextInputProcessor_Impl for SubornoTextService_Impl {
    fn Activate(
        &self,
        thread_manager: Ref<'_, windows::Win32::UI::TextServices::ITfThreadMgr>,
        client_id: u32,
    ) -> Result<()> {
        catch_com(|| {
            let thread_manager = thread_manager
                .as_ref()
                .ok_or_else(|| Error::from(E_POINTER))?;
            let manager_identity: IUnknown = thread_manager.cast()?;
            eprintln!(
                "TSF_ACTIVATE: thread-manager COM identity=0x{:X} client_id={client_id}",
                manager_identity.as_raw() as usize
            );
            eprintln!("TSF_ACTIVATE: acquiring ITfKeystrokeMgr for client {client_id}");
            let manager: ITfKeystrokeMgr = thread_manager.cast()?;
            let key_sink: ITfKeyEventSink = self.as_interface::<ITfKeyEventSink>().to_owned();
            eprintln!("TSF_ACTIVATE: advising ITfKeyEventSink");
            unsafe {
                if let Err(error) = manager.AdviseKeyEventSink(client_id, &key_sink, true) {
                    eprintln!("TSF_ACTIVATE: AdviseKeyEventSink failed: {error}");
                    return Err(error);
                }

                let preserved_key = TF_PRESERVEDKEY {
                    uVKey: b'B' as u32,
                    uModifiers: TF_MOD_CONTROL | TF_MOD_ALT,
                };
                let description = wide_null("Toggle Suborno Bengali input");
                eprintln!("TSF_ACTIVATE: preserving Ctrl+Alt+B");
                if let Err(error) = manager.PreserveKey(
                    client_id,
                    &GUID_PRESERVED_KEY_TOGGLE,
                    &preserved_key,
                    &description[..description.len().saturating_sub(1)],
                ) {
                    eprintln!("TSF_ACTIVATE: PreserveKey failed: {error}");
                    let _ = manager.UnadviseKeyEventSink(client_id);
                    return Err(error);
                }
            }
            eprintln!("TSF_ACTIVATE: key sink advised and preserved key registered");
            self.client_id.set(client_id);
            *self
                .keystroke_manager
                .try_borrow_mut()
                .map_err(|_| Error::from(E_FAIL))? = Some(manager);
            Ok(())
        })
    }

    fn Deactivate(&self) -> Result<()> {
        catch_com(|| {
            if let Some(manager) = self
                .keystroke_manager
                .try_borrow_mut()
                .map_err(|_| Error::from(E_FAIL))?
                .take()
            {
                let preserved_key = TF_PRESERVEDKEY {
                    uVKey: b'B' as u32,
                    uModifiers: TF_MOD_CONTROL | TF_MOD_ALT,
                };
                unsafe {
                    let _ = manager.UnpreserveKey(&GUID_PRESERVED_KEY_TOGGLE, &preserved_key);
                    manager.UnadviseKeyEventSink(self.client_id.get())?;
                }
            }
            self.client_id.set(0);
            self.state
                .try_borrow_mut()
                .map_err(|_| Error::from(E_FAIL))?
                .contexts
                .clear();
            Ok(())
        })
    }
}

impl ITfKeyEventSink_Impl for SubornoTextService_Impl {
    fn OnSetFocus(&self, foreground: BOOL) -> Result<()> {
        trace_tsf_key_event(
            "OnSetFocus",
            0,
            &format!("foreground={}", foreground.0 != 0),
        );
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        context: Ref<'_, ITfContext>,
        wparam: windows::Win32::Foundation::WPARAM,
        _lparam: windows::Win32::Foundation::LPARAM,
    ) -> Result<BOOL> {
        catch_com(|| {
            let context = context.as_ref().ok_or_else(|| Error::from(E_POINTER))?;
            let key = wparam.0 as u32;
            trace_tsf_key_event("OnTestKeyDown", key, "entered");

            let modifier_key = is_modifier_key(key);
            let modifier_chord = modifier_chord_is_down();
            if modifier_key || modifier_chord {
                trace_tsf_key_event(
                    "OnTestKeyDown",
                    key,
                    &format!(
                        "rejected modifier_key={modifier_key} modifier_chord={modifier_chord}"
                    ),
                );
                return Ok(BOOL(0));
            }
            let state = self.state.try_borrow().map_err(|_| Error::from(E_FAIL))?;
            if !state.enabled {
                trace_tsf_key_event("OnTestKeyDown", key, "rejected input_mode_disabled=true");
                return Ok(BOOL(0));
            }
            let composing = state
                .contexts
                .get(&context_id(context))
                .is_some_and(|context| !context.input_session.raw_input().is_empty());
            let text_key = is_text_key(key);
            let accepted = text_key || composing;
            trace_tsf_key_event(
                "OnTestKeyDown",
                key,
                &format!("text_key={text_key} composing={composing} accepted={accepted}"),
            );
            Ok(BOOL(i32::from(accepted)))
        })
    }

    fn OnTestKeyUp(
        &self,
        _context: Ref<'_, ITfContext>,
        _wparam: windows::Win32::Foundation::WPARAM,
        _lparam: windows::Win32::Foundation::LPARAM,
    ) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnKeyDown(
        &self,
        context: Ref<'_, ITfContext>,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> Result<BOOL> {
        catch_com(|| {
            let context = context.as_ref().ok_or_else(|| Error::from(E_POINTER))?;
            let key = wparam.0 as u32;
            trace_tsf_key_event("OnKeyDown", key, "entered");
            if is_modifier_key(key) || modifier_chord_is_down() {
                trace_tsf_key_event("OnKeyDown", key, "rejected modifier_chord=true");
                return Ok(BOOL(0));
            }
            let id = context_id(context);

            let action = {
                let mut state = self
                    .state
                    .try_borrow_mut()
                    .map_err(|_| Error::from(E_FAIL))?;
                if !state.enabled {
                    trace_tsf_key_event("OnKeyDown", key, "rejected input_mode_disabled=true");
                    return Ok(BOOL(0));
                }

                let context_state = state.contexts.entry(id).or_default();
                let composing = !context_state.input_session.raw_input().is_empty();

                if is_text_key(key) {
                    if let Some(character) = ascii_from_virtual_key(key) {
                        let repeated_text: String =
                            std::iter::repeat_n(character, key_repeat_count(lparam.0)).collect();
                        if context_state.input_session.append_text(&repeated_text)
                            != InputStatus::Updated
                        {
                            return Ok(BOOL(0));
                        }
                    }
                    let preedit = context_state.input_session.snapshot().preedit;
                    Some((EditAction::Update(preedit), true))
                } else if composing && key == VK_BACK.0 as u32 {
                    context_state.input_session.backspace();
                    if context_state.input_session.raw_input().is_empty() {
                        Some((EditAction::Cancel, true))
                    } else {
                        let preedit = context_state.input_session.snapshot().preedit;
                        Some((EditAction::Update(preedit), true))
                    }
                } else if composing && key == VK_ESCAPE.0 as u32 {
                    context_state.input_session.reset();
                    Some((EditAction::Cancel, true))
                } else if composing && key == VK_SPACE.0 as u32 {
                    let mut committed = {
                        let mut commit_session = context_state.input_session.clone();
                        commit_session.commit().text
                    };
                    committed.push(' ');
                    Some((EditAction::Finish(committed), true))
                } else if composing && key == VK_RETURN.0 as u32 {
                    let committed = {
                        let mut commit_session = context_state.input_session.clone();
                        commit_session.commit().text
                    };
                    Some((EditAction::Finish(committed), false))
                } else if composing && (key == VK_TAB.0 as u32 || key == VK_DOWN.0 as u32) {
                    if context_state.input_session.select_next_candidate() {
                        let snapshot = context_state.input_session.snapshot();
                        let selected = snapshot
                            .candidates
                            .get(snapshot.selected_candidate_index)
                            .map(|candidate| candidate.text.clone())
                            .unwrap_or(snapshot.preedit);
                        Some((EditAction::Update(selected), true))
                    } else {
                        None
                    }
                } else if composing && key == VK_UP.0 as u32 {
                    if context_state.input_session.select_previous_candidate() {
                        let snapshot = context_state.input_session.snapshot();
                        let selected = snapshot
                            .candidates
                            .get(snapshot.selected_candidate_index)
                            .map(|candidate| candidate.text.clone())
                            .unwrap_or(snapshot.preedit);
                        Some((EditAction::Update(selected), true))
                    } else {
                        None
                    }
                } else if composing {
                    if let Some(character) = ascii_from_virtual_key(key) {
                        let mut committed = {
                            let mut commit_session = context_state.input_session.clone();
                            commit_session.commit().text
                        };
                        committed.push(character);
                        Some((EditAction::Finish(committed), true))
                    } else {
                        let committed = {
                            let mut commit_session = context_state.input_session.clone();
                            commit_session.commit().text
                        };
                        Some((EditAction::Finish(committed), false))
                    }
                } else {
                    None
                }
            };

            let Some((action, eaten)) = action else {
                return Ok(BOOL(0));
            };
            self.request_action(context, id, action)?;
            Ok(BOOL(i32::from(eaten)))
        })
    }

    fn OnKeyUp(
        &self,
        _context: Ref<'_, ITfContext>,
        _wparam: windows::Win32::Foundation::WPARAM,
        _lparam: windows::Win32::Foundation::LPARAM,
    ) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnPreservedKey(&self, _context: Ref<'_, ITfContext>, guid: *const GUID) -> Result<BOOL> {
        catch_com(|| {
            if guid.is_null() {
                return Err(E_POINTER.into());
            }
            if unsafe { *guid } != GUID_PRESERVED_KEY_TOGGLE {
                return Ok(BOOL(0));
            }
            let mut state = self
                .state
                .try_borrow_mut()
                .map_err(|_| Error::from(E_FAIL))?;
            state.enabled = !state.enabled;
            Ok(BOOL(1))
        })
    }
}

#[implement(IClassFactory)]
struct SubornoClassFactory {
    _module_object: ModuleObject,
}

impl windows::Win32::System::Com::IClassFactory_Impl for SubornoClassFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<'_, IUnknown>,
        requested_iid: *const GUID,
        object: *mut *mut c_void,
    ) -> Result<()> {
        catch_com(|| {
            if object.is_null() || requested_iid.is_null() {
                return Err(E_POINTER.into());
            }
            unsafe {
                *object = null_mut();
            }
            if outer.as_ref().is_some() {
                return Err(HRESULT(0x80040110u32 as i32).into());
            }
            let requested_iid = unsafe { *requested_iid };
            if requested_iid != ITfTextInputProcessor::IID && requested_iid != IUnknown::IID {
                return Err(E_NOINTERFACE.into());
            }
            let service: ITfTextInputProcessor = SubornoTextService::new().into();
            unsafe {
                *object = service.into_raw();
            }
            Ok(())
        })
    }

    fn LockServer(&self, lock: BOOL) -> Result<()> {
        if lock.0 != 0 {
            SERVER_LOCKS.fetch_add(1, Ordering::AcqRel);
        } else {
            let _ = SERVER_LOCKS.try_update(Ordering::AcqRel, Ordering::Acquire, |value| {
                value.checked_sub(1)
            });
        }
        Ok(())
    }
}

fn catch_com<T>(callback: impl FnOnce() -> Result<T>) -> Result<T> {
    match catch_unwind(AssertUnwindSafe(callback)) {
        Ok(result) => result,
        Err(_) => Err(E_FAIL.into()),
    }
}

fn wide_null(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_slice(value: &str) -> Vec<u16> {
    value.encode_utf16().collect()
}

pub fn verify_registered_service() -> Result<()> {
    with_com_apartment(|| {
        eprintln!("TSF_SELF_TEST: creating ITfInputProcessorProfiles");
        let profiles: ITfInputProcessorProfiles = unsafe {
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?
        };

        eprintln!("TSF_SELF_TEST: checking Bengali (Bangladesh) profile state");
        let enabled = unsafe {
            profiles.IsEnabledLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                LANGUAGE_ID_BENGALI_BANGLADESH,
                &GUID_SUBORNO_BENGALI_PROFILE,
            )?
        };
        if enabled.0 == 0 {
            eprintln!("TSF_SELF_TEST: FAIL — the Suborno Bengali language profile is not enabled");
            return Err(E_FAIL.into());
        }
        eprintln!("TSF_SELF_TEST: PASS — Bengali language profile is enabled");

        eprintln!("TSF_SELF_TEST: creating ITfThreadMgr");
        let thread_manager: windows::Win32::UI::TextServices::ITfThreadMgr =
            unsafe { CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)? };
        eprintln!("TSF_SELF_TEST: activating host TSF thread manager");
        let _host_client_id = unsafe { thread_manager.Activate()? };
        let host_manager_identity: IUnknown = thread_manager.cast()?;
        eprintln!(
            "TSF_SELF_TEST: host thread-manager COM identity=0x{:X} host_client_id={_host_client_id}",
            host_manager_identity.as_raw() as usize
        );

        // Use a temporary profile for the current Windows input language. CI
        // images do not necessarily include a Bengali keyboard layout, and
        // changing the machine language would make this test environment-
        // dependent. TSF still activates the same registered COM text service
        // and supplies the service-owned TfClientId through this profile path.
        let current_language = unsafe { profiles.GetCurrentLanguage()? };
        let test_profile = GUID::from_u128(0x8f71_3a9d_1b42_4b50_9a13_70c2_45a8_e6f1);
        let description = wide_slice("Suborno TSF activation verification");
        let icon_path = [0u16];

        let mut previous_active_language = 0u16;
        let mut previous_active_profile = GUID::from_u128(0);
        let previous_profile_result = unsafe {
            profiles.GetActiveLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                &mut previous_active_language,
                &mut previous_active_profile,
            )
        };
        if let Err(error) = previous_profile_result {
            eprintln!("TSF_SELF_TEST: could not read prior active profile: {error}");
        }

        eprintln!(
            "TSF_SELF_TEST: adding temporary activation profile for language 0x{current_language:04X}"
        );
        unsafe {
            profiles.AddLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                current_language,
                &test_profile,
                &description,
                &icon_path,
                0,
            )?;
        }

        let activation_result: Result<()> = (|| -> Result<()> {
            eprintln!("TSF_SELF_TEST: enabling temporary activation profile");
            unsafe {
                profiles.EnableLanguageProfile(
                    &CLSID_SUBORNO_TEXT_SERVICE,
                    current_language,
                    &test_profile,
                    true,
                )?;
            }

            eprintln!("TSF_SELF_TEST: activating Suborno through TSF profile manager");
            unsafe {
                profiles.ActivateLanguageProfile(
                    &CLSID_SUBORNO_TEXT_SERVICE,
                    current_language,
                    &test_profile,
                )?;
            }

            let mut active_language = 0u16;
            let mut active_profile = GUID::from_u128(0);
            unsafe {
                profiles.GetActiveLanguageProfile(
                    &CLSID_SUBORNO_TEXT_SERVICE,
                    &mut active_language,
                    &mut active_profile,
                )?;
            }
            if active_language != current_language || active_profile != test_profile {
                eprintln!(
                    "TSF_SELF_TEST: FAIL — active profile mismatch (lang=0x{active_language:04X}, profile={active_profile:?})"
                );
                return Err(E_FAIL.into());
            }

            eprintln!("TSF_SELF_TEST: PASS — TSF reports the temporary profile as active");

            // Exercise the registered service through the same keystroke
            // manager route a desktop text application uses. The temporary
            // document context is created with the host's TfClientId.
            eprintln!("TSF_SELF_TEST: creating a temporary TSF document context");
            let document_manager = unsafe { thread_manager.CreateDocumentMgr()? };
            // The TSF text store must belong to an application window.
            // A null HWND can leave a test document manager outside the
            // foreground key-routing path even if SetFocus itself succeeds.
            let test_window = TestWindow::create()?;
            eprintln!(
                "TSF_SELF_TEST: created test HWND=0x{:X}",
                test_window.hwnd().0 as usize
            );
            let test_store_state = Rc::new(RefCell::new(TestTextStoreState {
                window: test_window.hwnd(),
                ..TestTextStoreState::default()
            }));
            let test_store: ITextStoreACP = TestTextStore {
                state: test_store_state.clone(),
            }
            .into();
            let test_store_unknown: IUnknown = test_store.cast()?;
            let mut test_context = None;
            let mut test_edit_cookie = 0u32;
            eprintln!("TSF_SELF_TEST: calling ITfDocumentMgr::CreateContext with ITextStoreACP");
            if let Err(error) = unsafe {
                document_manager.CreateContext(
                    _host_client_id,
                    0,
                    Some(&test_store_unknown),
                    &mut test_context,
                    &mut test_edit_cookie,
                )
            } {
                eprintln!("TSF_SELF_TEST: CreateContext failed: {error:?}");
                return Err(error);
            }
            eprintln!("TSF_SELF_TEST: CreateContext returned edit cookie {test_edit_cookie}");
            let test_context = test_context.ok_or_else(|| {
                eprintln!("TSF_SELF_TEST: CreateContext returned no ITfContext");
                Error::from(E_FAIL)
            })?;
            // The TSF manager advises the text-store sink when the context
            // is pushed onto the document stack, not when CreateContext returns.
            if let Err(error) = unsafe { document_manager.Push(&test_context) } {
                eprintln!("TSF_SELF_TEST: ITfDocumentMgr::Push failed: {error:?}");
                return Err(error);
            }
            if test_store_state.borrow().sink.is_none() {
                eprintln!("TSF_SELF_TEST: Push did not call ITextStoreACP::AdviseSink");
                return Err(E_FAIL.into());
            }
            eprintln!("TSF_SELF_TEST: ITextStoreACP::AdviseSink verified after Push");
            if let Err(error) = unsafe { thread_manager.SetFocus(&document_manager) } {
                eprintln!("TSF_SELF_TEST: ITfThreadMgr::SetFocus failed: {error:?}");
                return Err(error);
            }
            eprintln!("TSF_SELF_TEST: test document manager is pushed and focused");
            let focused_document_manager = unsafe { thread_manager.GetFocus()? };
            let focused_identity: IUnknown = focused_document_manager.cast()?;
            let pushed_identity: IUnknown = document_manager.cast()?;
            let focus_matches = focused_identity.as_raw() == pushed_identity.as_raw();
            eprintln!(
                "TSF_SELF_TEST: GetFocus identity=0x{:X}; pushed identity=0x{:X}; matches={focus_matches}",
                focused_identity.as_raw() as usize,
                pushed_identity.as_raw() as usize
            );
            if !focus_matches {
                return Err(E_FAIL.into());
            }

            let keystroke_manager: ITfKeystrokeMgr = thread_manager.cast()?;
            let keystroke_manager_identity: IUnknown = keystroke_manager.cast()?;
            eprintln!(
                "TSF_SELF_TEST: keystroke-manager COM identity=0x{:X}",
                keystroke_manager_identity.as_raw() as usize
            );
            let foreground_service = unsafe { keystroke_manager.GetForeground() };
            match foreground_service {
                Ok(class_id) => {
                    eprintln!("TSF_SELF_TEST: foreground text service CLSID is {class_id:?}")
                }
                Err(error) => eprintln!("TSF_SELF_TEST: GetForeground returned {error}"),
            }
            // The TIP may run in a different process from this test host.
            // A user-scoped marker and append-only trace file make callback
            // diagnostics visible across the COM server process boundary.
            let trace = TsfSelfTestTrace::begin()?;
            eprintln!(
                "TSF_SELF_TEST: cross-process key trace enabled at {}",
                trace.log_file.display()
            );
            // WM_KEYDOWN carries virtual-key identifiers (VK_A = 0x41),
            // not lowercase ASCII character codes (0x61).
            for key in b"AMI " {
                let wparam = windows::Win32::Foundation::WPARAM(*key as usize);
                let lparam = windows::Win32::Foundation::LPARAM(1);
                let should_eat = unsafe { keystroke_manager.TestKeyDown(wparam, lparam)? };
                if should_eat.0 == 0 {
                    eprintln!(
                        "TSF_SELF_TEST: callback trace before rejection:\n{}",
                        trace.read()
                    );
                    eprintln!(
                        "TSF_SELF_TEST: FAIL — TSF declined virtual key 0x{:02X}",
                        key
                    );
                    return Err(E_FAIL.into());
                }
                let was_eaten = unsafe { keystroke_manager.KeyDown(wparam, lparam)? };
                if was_eaten.0 == 0 {
                    eprintln!(
                        "TSF_SELF_TEST: callback trace before KeyDown rejection:\n{}",
                        trace.read()
                    );
                    eprintln!(
                        "TSF_SELF_TEST: FAIL — TSF did not consume virtual key 0x{:02X}",
                        key
                    );
                    return Err(E_FAIL.into());
                }
            }
            eprintln!(
                "TSF_SELF_TEST: cross-process key callback trace:\n{}",
                trace.read()
            );
            eprintln!("TSF_SELF_TEST: PASS — TSF accepted a-m-i-Space through ITfKeystrokeMgr");

            let committed_text = String::from_utf16_lossy(&test_store_state.borrow().text);
            eprintln!("TSF_SELF_TEST: committed text from TSF context: {committed_text:?}");
            if !committed_text.contains("আমি ") {
                eprintln!("TSF_SELF_TEST: FAIL — expected Bengali text `আমি ` was not found");
                return Err(E_FAIL.into());
            }

            unsafe {
                document_manager.Pop(0)?;
            }
            eprintln!(
                "TSF_SELF_TEST: PASS — Bengali composition and commit verified in TSF context"
            );
            Ok(())
        })();

        eprintln!("TSF_SELF_TEST: removing temporary activation profile");
        let _ = unsafe {
            profiles.EnableLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                current_language,
                &test_profile,
                false,
            )
        };
        let remove_result = unsafe {
            profiles.RemoveLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                current_language,
                &test_profile,
            )
        };

        let restore_result = if previous_active_profile != GUID::from_u128(0)
            && previous_active_language == current_language
        {
            eprintln!("TSF_SELF_TEST: restoring previously active Suborno profile");
            unsafe {
                profiles.ActivateLanguageProfile(
                    &CLSID_SUBORNO_TEXT_SERVICE,
                    previous_active_language,
                    &previous_active_profile,
                )
            }
        } else {
            Ok(())
        };

        eprintln!("TSF_SELF_TEST: deactivating host TSF thread manager");
        let deactivate_result = unsafe { thread_manager.Deactivate() };

        activation_result?;
        remove_result?;
        restore_result?;
        deactivate_result?;

        eprintln!("TSF_SELF_TEST: PASS — registered TSF profile activation completed");
        Ok(())
    })
}

/// Runs the complete native TSF integration self-test inside this DLL.
///
/// The EXE must call this exported entry point rather than its statically
/// linked copy of the Rust library. COM loads this DLL as a separate module,
/// so process-local atomics in the EXE and DLL are distinct instances.
#[unsafe(no_mangle)]
pub extern "system" fn SubornoRunSelfTest() -> HRESULT {
    catch_com(verify_registered_service)
        .map(|_| S_OK)
        .unwrap_or_else(|error| error.code())
}

/// Returns the class factory for the registered Suborno TSF COM class.
///
/// # Safety
/// COM callers must provide readable GUID pointers and a writable output pointer
/// for the duration of this call, as required by the COM ABI.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    class_id: *const GUID,
    requested_iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    catch_com(|| {
        if class_id.is_null() || requested_iid.is_null() || object.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *object = null_mut();
        }
        if unsafe { *class_id } != CLSID_SUBORNO_TEXT_SERVICE {
            return Err(HRESULT(0x80040111u32 as i32).into());
        }
        let iid = unsafe { *requested_iid };
        if iid != IClassFactory::IID && iid != IUnknown::IID {
            return Err(E_NOINTERFACE.into());
        }
        let factory: IClassFactory = SubornoClassFactory {
            _module_object: ModuleObject::new(),
        }
        .into();
        unsafe {
            *object = factory.into_raw();
        }
        Ok(())
    })
    .map(|_| S_OK)
    .unwrap_or_else(|error| error.code())
}

#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if LIVE_COM_OBJECTS.load(Ordering::Acquire) == 0 && SERVER_LOCKS.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    catch_com(register_server)
        .map(|_| S_OK)
        .unwrap_or_else(|error| error.code())
}

#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    catch_com(unregister_server)
        .map(|_| S_OK)
        .unwrap_or_else(|error| error.code())
}

fn register_server() -> Result<()> {
    let module_path = current_dll_path()?;
    register_com_class(&module_path)?;

    let registration = with_com_apartment(|| {
        let profiles: ITfInputProcessorProfiles = unsafe {
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?
        };
        unsafe {
            let _ = profiles.Register(&CLSID_SUBORNO_TEXT_SERVICE);
        }

        let description = wide_slice("Suborno (Bengali, Bangladesh)");
        let icon_path = wide_slice(&module_path.to_string_lossy());
        unsafe {
            profiles.AddLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                LANGUAGE_ID_BENGALI_BANGLADESH,
                &GUID_SUBORNO_BENGALI_PROFILE,
                &description,
                &icon_path,
                0,
            )?;
            profiles.EnableLanguageProfile(
                &CLSID_SUBORNO_TEXT_SERVICE,
                LANGUAGE_ID_BENGALI_BANGLADESH,
                &GUID_SUBORNO_BENGALI_PROFILE,
                true,
            )?;
        }

        let categories: ITfCategoryMgr =
            unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
        unsafe {
            categories.RegisterCategory(
                &CLSID_SUBORNO_TEXT_SERVICE,
                &GUID_TFCAT_TIP_KEYBOARD,
                &CLSID_SUBORNO_TEXT_SERVICE,
            )?;
        }
        Ok(())
    });

    match registration {
        Ok(()) => Ok(()),
        Err(error) => {
            if let Err(rollback_error) = unregister_server() {
                eprintln!("Suborno TSF registration rollback failed: {rollback_error}");
            }
            Err(error)
        }
    }
}

fn unregister_server() -> Result<()> {
    let profile_result = with_com_apartment(|| {
        let categories: ITfCategoryMgr =
            unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)? };
        // Remove every category this service has ever advertised. The UI
        // element capability is included for cleanup of earlier prototypes;
        // the current service does not implement ITfUIElementProvider.
        unsafe {
            let _ = categories.UnregisterCategory(
                &CLSID_SUBORNO_TEXT_SERVICE,
                &GUID_TFCAT_TIP_KEYBOARD,
                &CLSID_SUBORNO_TEXT_SERVICE,
            );
            let _ = categories.UnregisterCategory(
                &CLSID_SUBORNO_TEXT_SERVICE,
                &GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
                &CLSID_SUBORNO_TEXT_SERVICE,
            );
        }

        let profiles: ITfInputProcessorProfiles = unsafe {
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?
        };
        unsafe {
            profiles.Unregister(&CLSID_SUBORNO_TEXT_SERVICE)?;
        }
        Ok(())
    });
    let registry_result = unregister_com_class();
    profile_result?;
    registry_result
}

struct TestWindow(HWND);

impl TestWindow {
    fn create() -> Result<Self> {
        let class_name = wide_null("STATIC");
        let window_name = wide_null("Suborno TSF self-test");
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(window_name.as_ptr()),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                20,
                20,
                360,
                180,
                None,
                None,
                None,
                None,
            )?
        };
        unsafe {
            let _ = ShowWindow(window, SW_SHOW);
            let _ = SetForegroundWindow(window);
            let _ = SetFocus(Some(window));
        }
        Ok(Self(window))
    }

    fn hwnd(&self) -> HWND {
        self.0
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

fn with_com_apartment<T>(callback: impl FnOnce() -> Result<T>) -> Result<T> {
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let should_uninitialize = initialized.0 >= 0;
    if !should_uninitialize && initialized.0 != 0x80010106u32 as i32 {
        return Err(initialized.into());
    }
    let result = callback();
    if should_uninitialize {
        unsafe {
            CoUninitialize();
        }
    }
    result
}

fn current_dll_path() -> Result<PathBuf> {
    let mut module = null_mut();
    let address = DllGetClassObject as *const () as *const u16;
    let result = unsafe { GetModuleHandleExW(0x00000004 | 0x00000002, address, &mut module) };
    if result == 0 || module.is_null() {
        return Err(E_FAIL.into());
    }

    let mut buffer = vec![0u16; 32768];
    let length = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 || length as usize >= buffer.len() {
        return Err(E_FAIL.into());
    }
    buffer.truncate(length as usize);
    Ok(PathBuf::from(String::from_utf16_lossy(&buffer)))
}

fn register_com_class(module_path: &std::path::Path) -> Result<()> {
    const CLASS_KEY: &str = "CLSID\\{E1CC38E7-F986-4371-BA1D-A527CA600677}";
    let module = module_path.to_string_lossy();
    registry_set_string(CLASS_KEY, None, "Suborno Bengali IME Text Service")?;
    registry_set_string(&format!("{CLASS_KEY}\\InprocServer32"), None, &module)?;
    registry_set_string(
        &format!("{CLASS_KEY}\\InprocServer32"),
        Some("ThreadingModel"),
        "Apartment",
    )
}

fn unregister_com_class() -> Result<()> {
    const CLASS_KEY: &str = "CLSID\\{E1CC38E7-F986-4371-BA1D-A527CA600677}";
    let subkey = wide_null(CLASS_KEY);
    let result = unsafe { RegDeleteTreeW(hkey_classes_root(), subkey.as_ptr()) };
    if result == 0 || result == 2 || result == 3 {
        Ok(())
    } else {
        Err(hresult_from_win32(result as u32).into())
    }
}

fn registry_set_string(subkey: &str, value_name: Option<&str>, value: &str) -> Result<()> {
    let subkey = wide_null(subkey);
    let value_name = value_name.map(wide_null);
    let value = wide_null(value);
    let mut key = null_mut();
    let create_result = unsafe {
        RegCreateKeyExW(
            hkey_classes_root(),
            subkey.as_ptr(),
            0,
            null_mut(),
            0,
            0x0002,
            null_mut(),
            &mut key,
            null_mut(),
        )
    };
    if create_result != 0 {
        return Err(hresult_from_win32(create_result as u32).into());
    }

    let data = unsafe {
        std::slice::from_raw_parts(
            value.as_ptr() as *const u8,
            value.len() * std::mem::size_of::<u16>(),
        )
    };
    let write_result = unsafe {
        RegSetValueExW(
            key,
            value_name.as_ref().map_or(null(), |name| name.as_ptr()),
            0,
            1,
            data.as_ptr(),
            data.len() as u32,
        )
    };
    unsafe {
        RegCloseKey(key);
    }

    if write_result == 0 {
        Ok(())
    } else {
        Err(hresult_from_win32(write_result as u32).into())
    }
}

fn hkey_classes_root() -> *mut c_void {
    0x8000_0000u32 as i32 as isize as *mut c_void
}

fn hresult_from_win32(code: u32) -> HRESULT {
    HRESULT((0x8007_0000u32 | (code & 0xFFFF)) as i32)
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, file_name: *mut u16, size: u32) -> u32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(
        key: *mut c_void,
        subkey: *const u16,
        reserved: u32,
        class_name: *mut u16,
        options: u32,
        desired_access: u32,
        security_attributes: *mut c_void,
        result: *mut *mut c_void,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        key: *mut c_void,
        value_name: *const u16,
        reserved: u32,
        value_type: u32,
        data: *const u8,
        data_size: u32,
    ) -> i32;
    fn RegCloseKey(key: *mut c_void) -> i32;
    fn RegDeleteTreeW(key: *mut c_void, subkey: *const u16) -> i32;
}

#[cfg(test)]
mod key_character_tests {
    use super::ascii_with_modifiers;

    #[test]
    fn letters_follow_shift_caps_lock_xor() {
        assert_eq!(
            ascii_with_modifiers(b'T' as u32, false, false, false),
            Some('t')
        );
        assert_eq!(
            ascii_with_modifiers(b'T' as u32, true, false, false),
            Some('T')
        );
        assert_eq!(
            ascii_with_modifiers(b'T' as u32, false, true, false),
            Some('T')
        );
        assert_eq!(
            ascii_with_modifiers(b'T' as u32, true, true, false),
            Some('t')
        );
    }

    #[test]
    fn number_row_and_punctuation_follow_shift_state() {
        assert_eq!(
            ascii_with_modifiers(b'1' as u32, false, false, false),
            Some('1')
        );
        assert_eq!(
            ascii_with_modifiers(b'1' as u32, true, false, false),
            Some('!')
        );
        assert_eq!(ascii_with_modifiers(0xBA, false, false, false), Some(';'));
        assert_eq!(ascii_with_modifiers(0xBA, true, false, false), Some(':'));
        assert_eq!(ascii_with_modifiers(0xDC, true, false, false), Some('|'));
    }

    #[test]
    fn numpad_digits_require_num_lock() {
        assert_eq!(ascii_with_modifiers(0x61, false, false, false), None);
        assert_eq!(ascii_with_modifiers(0x60, false, false, true), Some('0'));
        assert_eq!(ascii_with_modifiers(0x69, false, false, true), Some('9'));
    }
}
