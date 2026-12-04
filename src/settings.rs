//! Versioned, validated Suborno user settings with crash-safe replacement.

use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::UNIX_EPOCH,
};

const SETTINGS_VERSION: usize = 2;
const LEGACY_SETTINGS_VERSION: usize = 1;
const MAXIMUM_SETTINGS_LINE_LENGTH: usize = 4096;
const MAXIMUM_FONT_FACE_CODE_POINTS: usize = 32;
static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StartMode {
    #[default]
    LastState,
    Topbar,
    SystemTray,
    MainWindow,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SwitchingMode {
    #[default]
    PerApplicationWindow,
    Global,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CandidateOrientation {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextEncoding {
    #[default]
    Unicode,
    Ansi,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneralSettings {
    pub remember_last_input_layout: bool,
    pub start_with_windows: bool,
    pub start_mode: StartMode,
    pub switching_mode: SwitchingMode,
    pub last_ui_mode: String,
    pub last_bangla_layout_id: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            remember_last_input_layout: true,
            start_with_windows: false,
            start_mode: StartMode::LastState,
            switching_mode: SwitchingMode::PerApplicationWindow,
            last_ui_mode: "topbar".to_owned(),
            last_bangla_layout_id: "suborno-phonetic".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterfaceSettings {
    pub theme_id: String,
    pub language: String,
    pub font_family: String,
    pub show_candidate_window: bool,
    pub next_word_prediction_enabled: bool,
    pub candidate_orientation: CandidateOrientation,
    pub candidate_fixed_height: bool,
    pub use_os_default_bangla_font: bool,
    pub enable_sliding_effect: bool,
    pub follow_caret: bool,
    pub follow_mouse_pointer_if_caret_tracking_fails: bool,
}

impl Default for InterfaceSettings {
    fn default() -> Self {
        Self {
            theme_id: "suborno-dark".to_owned(),
            language: "system".to_owned(),
            font_family: String::new(),
            show_candidate_window: true,
            next_word_prediction_enabled: false,
            candidate_orientation: CandidateOrientation::Vertical,
            candidate_fixed_height: true,
            use_os_default_bangla_font: true,
            enable_sliding_effect: true,
            follow_caret: true,
            follow_mouse_pointer_if_caret_tracking_fails: true,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TopbarSettings {
    pub idle_dimming_enabled: bool,
    pub idle_opacity_percent: u32,
    pub idle_time_seconds: u32,
    pub remember_position: bool,
    pub position_x: i32,
    pub position_y: i32,
}

impl Default for TopbarSettings {
    fn default() -> Self {
        Self {
            idle_dimming_enabled: true,
            idle_opacity_percent: 50,
            idle_time_seconds: 10,
            remember_position: true,
            position_x: -1,
            position_y: -1,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputSettings {
    pub layout_switch_shortcut: String,
    pub disable_encoding_shortcut: bool,
    pub map_numpad_to_bangla_numbers: bool,
    pub change_locale_to_bn_bd_when_layout_not_english: bool,
    pub ignore_caps_lock_state_in_bangla: bool,
    pub select_candidate_using_number_keys: bool,
    pub preferred_encoding: TextEncoding,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            layout_switch_shortcut: "F10".to_owned(),
            disable_encoding_shortcut: false,
            map_numpad_to_bangla_numbers: true,
            change_locale_to_bn_bd_when_layout_not_english: true,
            ignore_caps_lock_state_in_bangla: false,
            select_candidate_using_number_keys: true,
            preferred_encoding: TextEncoding::Unicode,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EngineSettings {
    pub active_layout_id: String,
    pub candidate_limit: usize,
    pub learning_enabled: bool,
    pub phonetic_correction: bool,
    pub typing_style: String,
    pub general: GeneralSettings,
    pub ui: InterfaceSettings,
    pub topbar: TopbarSettings,
    pub input: InputSettings,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            active_layout_id: "suborno-phonetic".to_owned(),
            candidate_limit: 16,
            learning_enabled: true,
            phonetic_correction: true,
            typing_style: "normal".to_owned(),
            general: GeneralSettings::default(),
            ui: InterfaceSettings::default(),
            topbar: TopbarSettings::default(),
            input: InputSettings::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsStatus {
    Ok,
    IoError,
    InvalidFormat,
    UnsupportedVersion,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingsLoadResult {
    pub settings: EngineSettings,
    pub status: SettingsStatus,
    pub error: String,
    pub file_existed: bool,
}

impl Default for SettingsLoadResult {
    fn default() -> Self {
        Self {
            settings: EngineSettings::default(),
            status: SettingsStatus::Ok,
            error: String::new(),
            file_existed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FileStamp {
    pub exists: bool,
    pub size: u64,
    pub modified_nanos_since_epoch: u128,
}

#[derive(Clone, Debug)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> SettingsLoadResult {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return SettingsLoadResult {
                    file_existed: false,
                    ..SettingsLoadResult::default()
                };
            }
            Err(error) => {
                return SettingsLoadResult {
                    status: SettingsStatus::IoError,
                    error: format!("Unable to open settings file: {error}"),
                    file_existed: self.path.exists(),
                    ..SettingsLoadResult::default()
                };
            }
        };

        let mut result = SettingsLoadResult {
            file_existed: true,
            ..SettingsLoadResult::default()
        };
        let mut settings = EngineSettings::default();
        let mut version = None;
        let mut has_layout = false;
        let mut has_candidate_limit = false;
        let mut has_learning = false;
        let mut seen_keys = HashSet::new();
        let mut reader = BufReader::new(file);
        let mut bytes = Vec::new();

        loop {
            bytes.clear();
            let read_count = match reader.read_until(b'\n', &mut bytes) {
                Ok(count) => count,
                Err(error) => {
                    result.status = SettingsStatus::IoError;
                    result.error = format!("Failed while reading settings: {error}");
                    return result;
                }
            };
            if read_count == 0 {
                break;
            }
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            if bytes.is_empty() {
                continue;
            }
            if bytes.len() > MAXIMUM_SETTINGS_LINE_LENGTH {
                result.status = SettingsStatus::InvalidFormat;
                result.error = "Settings line exceeds the maximum supported length".to_owned();
                return result;
            }

            let line = match std::str::from_utf8(&bytes) {
                Ok(line) => line,
                Err(_) => {
                    result.status = SettingsStatus::InvalidFormat;
                    result.error = "Settings file is not valid UTF-8".to_owned();
                    return result;
                }
            };
            let Some((key, value)) = line.split_once('=') else {
                result.status = SettingsStatus::InvalidFormat;
                result.error = "Malformed settings line".to_owned();
                return result;
            };
            if !seen_keys.insert(key.to_owned()) {
                result.status = SettingsStatus::InvalidFormat;
                result.error = "Duplicate settings key".to_owned();
                return result;
            }

            if key == "version" {
                let Some(parsed) = parse_unsigned(value) else {
                    result.status = SettingsStatus::InvalidFormat;
                    result.error = "Invalid settings version".to_owned();
                    return result;
                };
                version = Some(parsed);
                continue;
            }

            if !parse_settings_value(&mut settings, key, value) {
                result.status = SettingsStatus::InvalidFormat;
                result.error = format!("Invalid or unknown settings key: {key}");
                return result;
            }
            has_layout |= key == "active_layout";
            has_candidate_limit |= key == "candidate_limit";
            has_learning |= key == "learning_enabled";
        }

        let Some(version) = version else {
            result.status = SettingsStatus::InvalidFormat;
            result.error = "Missing settings version".to_owned();
            return result;
        };
        if version != LEGACY_SETTINGS_VERSION && version != SETTINGS_VERSION {
            result.status = SettingsStatus::UnsupportedVersion;
            result.error = "Unsupported settings version".to_owned();
            return result;
        }
        if !has_layout || !has_candidate_limit || !has_learning {
            result.status = SettingsStatus::InvalidFormat;
            result.error = "Missing required engine settings".to_owned();
            return result;
        }
        if !validate(&settings) {
            result.status = SettingsStatus::InvalidFormat;
            result.error = "Settings values are outside the supported range".to_owned();
            return result;
        }

        result.settings = settings;
        result
    }

    pub fn save(&self, settings: &EngineSettings) -> SettingsStatus {
        if !validate(settings) {
            return SettingsStatus::InvalidFormat;
        }

        let parent = self
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if fs::create_dir_all(parent).is_err() {
            return SettingsStatus::IoError;
        }

        let data = serialize(settings);
        if atomic_replace(&self.path, data.as_bytes()).is_ok() {
            SettingsStatus::Ok
        } else {
            SettingsStatus::IoError
        }
    }

    pub fn file_stamp(&self) -> FileStamp {
        let Ok(metadata) = fs::metadata(&self.path) else {
            return FileStamp::default();
        };
        if !metadata.is_file() {
            return FileStamp::default();
        }
        let modified_nanos_since_epoch = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |duration| duration.as_nanos());
        FileStamp {
            exists: true,
            size: metadata.len(),
            modified_nanos_since_epoch,
        }
    }
}

fn valid_value_string(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| !matches!(character, '=' | '\r' | '\n' | '\0'))
}

fn valid_layout_id(value: &str) -> bool {
    valid_value_string(value)
}

fn valid_theme_id(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

fn valid_font_family(value: &str) -> bool {
    if value.chars().count() > MAXIMUM_FONT_FACE_CODE_POINTS {
        return false;
    }
    value.chars().all(|character| {
        if character == '=' || character == '\r' || character == '\n' || character == '\0' {
            return false;
        }
        if (character as u32) < 0xA0 {
            character.is_ascii_alphanumeric()
                || matches!(character, ' ' | '-' | '_' | '.' | '(' | ')')
        } else {
            !character.is_control()
        }
    })
}

fn valid_switching_shortcut(value: &str) -> bool {
    matches!(
        value,
        "F1" | "F2" | "F3" | "F4" | "F10" | "F12" | "Ctrl+Space" | "Alt+Shift" | "Win+Space"
    )
}

fn valid_ui_mode(value: &str) -> bool {
    matches!(value, "topbar" | "tray" | "window")
}

fn valid_ui_language(value: &str) -> bool {
    matches!(value, "system" | "en" | "bn")
}

fn validate(settings: &EngineSettings) -> bool {
    valid_layout_id(&settings.active_layout_id)
        && (1..=100).contains(&settings.candidate_limit)
        && valid_theme_id(&settings.ui.theme_id)
        && valid_font_family(&settings.ui.font_family)
        && valid_ui_language(&settings.ui.language)
        && valid_ui_mode(&settings.general.last_ui_mode)
        && valid_layout_id(&settings.general.last_bangla_layout_id)
        && settings.topbar.idle_opacity_percent <= 100
        && (1..=3600).contains(&settings.topbar.idle_time_seconds)
        && (-32768..=32767).contains(&settings.topbar.position_x)
        && (-32768..=32767).contains(&settings.topbar.position_y)
        && valid_switching_shortcut(&settings.input.layout_switch_shortcut)
        && matches!(settings.typing_style.as_str(), "normal" | "traditional")
}

fn parse_unsigned(value: &str) -> Option<usize> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn parse_signed(value: &str) -> Option<i32> {
    let digits = value.strip_prefix('-').unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_settings_value(settings: &mut EngineSettings, key: &str, value: &str) -> bool {
    macro_rules! set_bool {
        ($field:expr) => {
            match parse_bool(value) {
                Some(parsed) => $field = parsed,
                None => return false,
            }
        };
    }
    macro_rules! set_string {
        ($field:expr, $valid:expr) => {{
            if !($valid)(value) {
                return false;
            }
            $field = value.to_owned();
        }};
    }

    match key {
        "active_layout" => set_string!(settings.active_layout_id, valid_layout_id),
        "candidate_limit" => {
            let Some(parsed) = parse_unsigned(value).filter(|number| (1..=100).contains(number))
            else {
                return false;
            };
            settings.candidate_limit = parsed;
        }
        "learning_enabled" => set_bool!(settings.learning_enabled),
        "phonetic_correction" => set_bool!(settings.phonetic_correction),
        "typing_style" => {
            if !matches!(value, "normal" | "traditional") {
                return false;
            }
            settings.typing_style = value.to_owned();
        }
        "remember_last_input_layout" => set_bool!(settings.general.remember_last_input_layout),
        "last_ui_mode" => set_string!(settings.general.last_ui_mode, valid_ui_mode),
        "last_bangla_layout_id" => {
            set_string!(settings.general.last_bangla_layout_id, valid_layout_id)
        }
        "start_with_windows" => set_bool!(settings.general.start_with_windows),
        "start_mode" => {
            settings.general.start_mode = match value {
                "last-state" => StartMode::LastState,
                "topbar" => StartMode::Topbar,
                "system-tray" => StartMode::SystemTray,
                "main-window" => StartMode::MainWindow,
                _ => return false,
            };
        }
        "switching_mode" => {
            settings.general.switching_mode = match value {
                "per-application-window" => SwitchingMode::PerApplicationWindow,
                "global" => SwitchingMode::Global,
                _ => return false,
            };
        }
        "theme_id" => set_string!(settings.ui.theme_id, valid_theme_id),
        "font_family" => {
            if !valid_font_family(value) {
                return false;
            }
            settings.ui.font_family = value.to_owned();
        }
        "language" => set_string!(settings.ui.language, valid_ui_language),
        "show_candidate_window" => set_bool!(settings.ui.show_candidate_window),
        "next_word_prediction_enabled" => set_bool!(settings.ui.next_word_prediction_enabled),
        "candidate_orientation" => {
            settings.ui.candidate_orientation = match value {
                "vertical" => CandidateOrientation::Vertical,
                "horizontal" => CandidateOrientation::Horizontal,
                _ => return false,
            };
        }
        "candidate_fixed_height" => set_bool!(settings.ui.candidate_fixed_height),
        "use_os_default_bangla_font" => set_bool!(settings.ui.use_os_default_bangla_font),
        "enable_sliding_effect" => set_bool!(settings.ui.enable_sliding_effect),
        "follow_caret" => set_bool!(settings.ui.follow_caret),
        "follow_mouse_pointer_if_caret_tracking_fails" => {
            set_bool!(settings.ui.follow_mouse_pointer_if_caret_tracking_fails)
        }
        "idle_dimming_enabled" => set_bool!(settings.topbar.idle_dimming_enabled),
        "idle_opacity_percent" => {
            let Some(parsed) = parse_unsigned(value).filter(|number| *number <= 100) else {
                return false;
            };
            settings.topbar.idle_opacity_percent = parsed as u32;
        }
        "idle_time_seconds" => {
            let Some(parsed) = parse_unsigned(value).filter(|number| (1..=3600).contains(number))
            else {
                return false;
            };
            settings.topbar.idle_time_seconds = parsed as u32;
        }
        "remember_topbar_position" => set_bool!(settings.topbar.remember_position),
        "topbar_position_x" => {
            let Some(parsed) =
                parse_signed(value).filter(|number| (-32768..=32767).contains(number))
            else {
                return false;
            };
            settings.topbar.position_x = parsed;
        }
        "topbar_position_y" => {
            let Some(parsed) =
                parse_signed(value).filter(|number| (-32768..=32767).contains(number))
            else {
                return false;
            };
            settings.topbar.position_y = parsed;
        }
        "layout_switch_shortcut" => set_string!(
            settings.input.layout_switch_shortcut,
            valid_switching_shortcut
        ),
        "disable_encoding_shortcut" => set_bool!(settings.input.disable_encoding_shortcut),
        "map_numpad_to_bangla_numbers" => set_bool!(settings.input.map_numpad_to_bangla_numbers),
        "change_locale_to_bn_bd_when_layout_not_english" => {
            set_bool!(
                settings
                    .input
                    .change_locale_to_bn_bd_when_layout_not_english
            )
        }
        "ignore_caps_lock_state_in_bangla" => {
            set_bool!(settings.input.ignore_caps_lock_state_in_bangla)
        }
        "select_candidate_using_number_keys" => {
            set_bool!(settings.input.select_candidate_using_number_keys)
        }
        "preferred_encoding" => {
            settings.input.preferred_encoding = match value {
                "unicode" => TextEncoding::Unicode,
                "ansi" => TextEncoding::Ansi,
                _ => return false,
            };
        }
        _ => return false,
    }
    true
}

fn serialize(settings: &EngineSettings) -> String {
    let boolean = |value: bool| if value { "true" } else { "false" };
    let start_mode = match settings.general.start_mode {
        StartMode::LastState => "last-state",
        StartMode::Topbar => "topbar",
        StartMode::SystemTray => "system-tray",
        StartMode::MainWindow => "main-window",
    };
    let switching_mode = match settings.general.switching_mode {
        SwitchingMode::PerApplicationWindow => "per-application-window",
        SwitchingMode::Global => "global",
    };
    let orientation = match settings.ui.candidate_orientation {
        CandidateOrientation::Vertical => "vertical",
        CandidateOrientation::Horizontal => "horizontal",
    };
    let encoding = match settings.input.preferred_encoding {
        TextEncoding::Unicode => "unicode",
        TextEncoding::Ansi => "ansi",
    };

    format!(
        concat!(
            "version={}\n",
            "active_layout={}\n",
            "candidate_limit={}\n",
            "learning_enabled={}\n",
            "phonetic_correction={}\n",
            "typing_style={}\n",
            "remember_last_input_layout={}\n",
            "start_with_windows={}\n",
            "start_mode={}\n",
            "switching_mode={}\n",
            "last_ui_mode={}\n",
            "last_bangla_layout_id={}\n",
            "theme_id={}\n",
            "font_family={}\n",
            "language={}\n",
            "show_candidate_window={}\n",
            "next_word_prediction_enabled={}\n",
            "candidate_orientation={}\n",
            "candidate_fixed_height={}\n",
            "use_os_default_bangla_font={}\n",
            "enable_sliding_effect={}\n",
            "follow_caret={}\n",
            "follow_mouse_pointer_if_caret_tracking_fails={}\n",
            "idle_dimming_enabled={}\n",
            "idle_opacity_percent={}\n",
            "idle_time_seconds={}\n",
            "remember_topbar_position={}\n",
            "topbar_position_x={}\n",
            "topbar_position_y={}\n",
            "layout_switch_shortcut={}\n",
            "disable_encoding_shortcut={}\n",
            "map_numpad_to_bangla_numbers={}\n",
            "change_locale_to_bn_bd_when_layout_not_english={}\n",
            "ignore_caps_lock_state_in_bangla={}\n",
            "select_candidate_using_number_keys={}\n",
            "preferred_encoding={}\n"
        ),
        SETTINGS_VERSION,
        settings.active_layout_id,
        settings.candidate_limit,
        boolean(settings.learning_enabled),
        boolean(settings.phonetic_correction),
        settings.typing_style,
        boolean(settings.general.remember_last_input_layout),
        boolean(settings.general.start_with_windows),
        start_mode,
        switching_mode,
        settings.general.last_ui_mode,
        settings.general.last_bangla_layout_id,
        settings.ui.theme_id,
        settings.ui.font_family,
        settings.ui.language,
        boolean(settings.ui.show_candidate_window),
        boolean(settings.ui.next_word_prediction_enabled),
        orientation,
        boolean(settings.ui.candidate_fixed_height),
        boolean(settings.ui.use_os_default_bangla_font),
        boolean(settings.ui.enable_sliding_effect),
        boolean(settings.ui.follow_caret),
        boolean(settings.ui.follow_mouse_pointer_if_caret_tracking_fails),
        boolean(settings.topbar.idle_dimming_enabled),
        settings.topbar.idle_opacity_percent,
        settings.topbar.idle_time_seconds,
        boolean(settings.topbar.remember_position),
        settings.topbar.position_x,
        settings.topbar.position_y,
        settings.input.layout_switch_shortcut,
        boolean(settings.input.disable_encoding_shortcut),
        boolean(settings.input.map_numpad_to_bangla_numbers),
        boolean(
            settings
                .input
                .change_locale_to_bn_bd_when_layout_not_english
        ),
        boolean(settings.input.ignore_caps_lock_state_in_bangla),
        boolean(settings.input.select_candidate_using_number_keys),
        encoding,
    )
}

fn atomic_replace(destination: &Path, data: &[u8]) -> std::io::Result<()> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let sequence = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temporary = parent.join(format!(
        ".suborno-settings-{}-{sequence}.tmp",
        std::process::id()
    ));

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let write_result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        Ok(())
    })();
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }

    let replace_result = replace_file(&temporary, destination);
    if replace_result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    replace_result
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(
            existing_file_name: *const u16,
            new_file_name: *const u16,
            flags: u32,
        ) -> i32;
    }

    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
    let success = unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0x1 | 0x8) };
    if success != 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(source, destination)
}

#[cfg(test)]
mod tests {
    use super::{
        CandidateOrientation, EngineSettings, SettingsStatus, SettingsStore, StartMode,
        SwitchingMode, TextEncoding,
    };
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
    };

    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn temporary_settings_path(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "suborno-settings-{label}-{}-{}.conf",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn round_trips_all_version_two_settings() {
        let path = temporary_settings_path("roundtrip");
        let store = SettingsStore::new(&path);
        let mut settings = EngineSettings::default();
        settings.candidate_limit = 24;
        settings.learning_enabled = false;
        settings.general.remember_last_input_layout = false;
        settings.general.start_with_windows = true;
        settings.general.start_mode = StartMode::SystemTray;
        settings.general.switching_mode = SwitchingMode::Global;
        settings.general.last_ui_mode = "tray".to_owned();
        settings.general.last_bangla_layout_id = "suborno-smart".to_owned();
        settings.ui.theme_id = "suborno-glass".to_owned();
        settings.ui.language = "bn".to_owned();
        settings.ui.font_family = "Noto Sans Bengali".to_owned();
        settings.ui.show_candidate_window = false;
        settings.ui.next_word_prediction_enabled = true;
        settings.ui.candidate_orientation = CandidateOrientation::Horizontal;
        settings.ui.candidate_fixed_height = false;
        settings.ui.use_os_default_bangla_font = false;
        settings.ui.enable_sliding_effect = false;
        settings.ui.follow_caret = false;
        settings.ui.follow_mouse_pointer_if_caret_tracking_fails = false;
        settings.topbar.idle_dimming_enabled = false;
        settings.topbar.idle_opacity_percent = 35;
        settings.topbar.idle_time_seconds = 45;
        settings.topbar.remember_position = false;
        settings.topbar.position_x = 320;
        settings.topbar.position_y = 40;
        settings.input.layout_switch_shortcut = "Alt+Shift".to_owned();
        settings.input.disable_encoding_shortcut = true;
        settings.input.map_numpad_to_bangla_numbers = false;
        settings
            .input
            .change_locale_to_bn_bd_when_layout_not_english = false;
        settings.input.ignore_caps_lock_state_in_bangla = true;
        settings.input.select_candidate_using_number_keys = false;
        settings.input.preferred_encoding = TextEncoding::Ansi;

        assert_eq!(store.save(&settings), SettingsStatus::Ok);
        let loaded = store.load();
        assert_eq!(loaded.status, SettingsStatus::Ok);
        assert_eq!(loaded.settings, settings);
        assert!(loaded.file_existed);
        assert!(store.file_stamp().exists);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn missing_file_returns_defaults_and_existing_malformed_file_fails() {
        let path = temporary_settings_path("missing");
        let store = SettingsStore::new(&path);
        let first = store.load();
        assert_eq!(first.status, SettingsStatus::Ok);
        assert!(!first.file_existed);
        assert_eq!(first.settings, EngineSettings::default());

        fs::write(&path, "not-a-settings-line\n").unwrap();
        let malformed = store.load();
        assert_eq!(malformed.status, SettingsStatus::InvalidFormat);
        assert!(malformed.file_existed);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn migrates_version_one_settings_to_current_defaults() {
        let path = temporary_settings_path("v1");
        fs::write(
            &path,
            "version=1\nactive_layout=probhat\ncandidate_limit=12\nlearning_enabled=false\n",
        )
        .unwrap();
        let store = SettingsStore::new(&path);
        let loaded = store.load();
        assert_eq!(loaded.status, SettingsStatus::Ok);
        assert_eq!(loaded.settings.active_layout_id, "probhat");
        assert_eq!(loaded.settings.candidate_limit, 12);
        assert!(!loaded.settings.learning_enabled);
        assert_eq!(loaded.settings.ui.theme_id, "suborno-dark");
        assert_eq!(store.save(&loaded.settings), SettingsStatus::Ok);
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .starts_with("version=2\n")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_duplicate_keys_unsupported_versions_and_invalid_values() {
        let path = temporary_settings_path("invalid");
        let store = SettingsStore::new(&path);
        fs::write(
            &path,
            "version=2\nactive_layout=suborno-phonetic\nactive_layout=probhat\ncandidate_limit=16\nlearning_enabled=true\n",
        )
        .unwrap();
        assert_eq!(store.load().status, SettingsStatus::InvalidFormat);

        fs::write(&path, "version=99\nactive_layout=suborno-phonetic\ncandidate_limit=16\nlearning_enabled=true\n").unwrap();
        assert_eq!(store.load().status, SettingsStatus::UnsupportedVersion);

        let mut invalid = EngineSettings::default();
        invalid.input.layout_switch_shortcut = "F99".to_owned();
        assert_eq!(store.save(&invalid), SettingsStatus::InvalidFormat);
        invalid = EngineSettings::default();
        invalid.topbar.idle_opacity_percent = 101;
        assert_eq!(store.save(&invalid), SettingsStatus::InvalidFormat);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_crlf_font_control_and_overlong_font_names() {
        let path = temporary_settings_path("font");
        let store = SettingsStore::new(&path);
        fs::write(&path, "version=2\r\nactive_layout=suborno-phonetic\r\ncandidate_limit=16\r\nlearning_enabled=true\r\n").unwrap();
        assert_eq!(store.load().status, SettingsStatus::InvalidFormat);

        let mut invalid = EngineSettings::default();
        invalid.ui.font_family = "Bad=Name".to_owned();
        assert_eq!(store.save(&invalid), SettingsStatus::InvalidFormat);
        invalid.ui.font_family = "ThisFontNameIsFarTooLongForGdiFaces".to_owned();
        assert_eq!(store.save(&invalid), SettingsStatus::InvalidFormat);
        let _ = fs::remove_file(path);
    }
}
