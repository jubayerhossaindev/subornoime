// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Suborno IME Authors

#include "SettingsStore.h"
#include "Define.h"
#include "Globals.h"
#include "RegKey.h"

#include "suborno/platform/windows/app_paths.hpp"
#include "suborno/settings/settings.hpp"

#include <shlobj.h>
#include <string_view>
#include <filesystem>
#include <fstream>
#include <sstream>

namespace suborno::tsf {

using namespace suborno::engine;

namespace {

std::vector<LayoutId> ParseEnabledLayouts(const std::wstring& csv) {
  std::vector<LayoutId> out;
  std::wstringstream ss(csv);
  std::wstring item;
  while (std::getline(ss, item, L',')) {
    if (item.empty()) continue;
    try {
      const unsigned long val = std::stoul(item);
      switch (val) {
        case 1: out.push_back(LayoutId::BornoPhonetic); break;
        case 2: out.push_back(LayoutId::Khipro); break;
        case 3: out.push_back(LayoutId::AvroPhonetic); break;
        case 5: out.push_back(LayoutId::National); break;
        case 6: out.push_back(LayoutId::Probhat); break;
        default: break;
      }
    } catch (...) {
    }
  }
  if (out.empty()) {
    out.push_back(LayoutId::BornoPhonetic);
  }
  return out;
}

std::wstring FormatEnabledLayouts(const std::vector<LayoutId>& layouts) {
  std::wstring out;
  for (size_t i = 0; i < layouts.size(); ++i) {
    if (i > 0) out += L",";
    out += std::to_wstring(static_cast<uint32_t>(layouts[i]));
  }
  if (out.empty()) out = L"1";
  return out;
}

std::wstring GetUserSubornoDir() {
  wchar_t appData[MAX_PATH] = {};
  if (SUCCEEDED(SHGetFolderPathW(nullptr, CSIDL_APPDATA, nullptr, 0, appData))) {
    std::wstring dir = std::wstring(appData) + L"\\Suborno";
    CreateDirectoryW(dir.c_str(), nullptr);
    return dir;
  }
  return L"";
}

std::filesystem::path GetCoreSettingsPath() {
  std::filesystem::path path;
  if (FAILED(suborno::platform::windows::get_user_settings_path(path))) return {};
  return path;
}

std::string CoreLayoutId(LayoutId layout) {
  switch (layout) {
    case LayoutId::BornoPhonetic: return "suborno-phonetic";
    case LayoutId::AvroPhonetic: return "avro-phonetic";
    case LayoutId::Khipro: return "khipro";
    case LayoutId::National: return "national";
    case LayoutId::Probhat: return "probhat";
  }
  return "suborno-phonetic";
}

LayoutId LegacyLayoutId(std::string_view layout) {
  if (layout == "avro-phonetic") return LayoutId::AvroPhonetic;
  if (layout == "khipro") return LayoutId::Khipro;
  if (layout == "national") return LayoutId::National;
  if (layout == "probhat") return LayoutId::Probhat;
  return LayoutId::BornoPhonetic;
}

bool LegacyLayoutMatches(std::string_view coreLayout, LayoutId legacyLayout) {
  return LegacyLayoutId(coreLayout) == legacyLayout;
}

std::string CoreThemeId(ThemeId theme) {
  switch (theme) {
    case ThemeId::Air: return "suborno-air";
    case ThemeId::Blue: return "suborno-blue";
    case ThemeId::Classic: return "suborno-classic";
    case ThemeId::Cream: return "suborno-cream";
    case ThemeId::Glass: return "suborno-glass";
    case ThemeId::Light: return "suborno-light";
    case ThemeId::Mist: return "suborno-mist";
    case ThemeId::Pearl: return "suborno-pearl";
    case ThemeId::Silk: return "suborno-silk";
    case ThemeId::Default:
    default: return "suborno-dark";
  }
}

ThemeId LegacyThemeId(std::string_view theme) {
  if (theme == "suborno-air") return ThemeId::Air;
  if (theme == "suborno-blue") return ThemeId::Blue;
  if (theme == "suborno-classic") return ThemeId::Classic;
  if (theme == "suborno-cream") return ThemeId::Cream;
  if (theme == "suborno-glass") return ThemeId::Glass;
  if (theme == "suborno-light") return ThemeId::Light;
  if (theme == "suborno-mist") return ThemeId::Mist;
  if (theme == "suborno-pearl") return ThemeId::Pearl;
  if (theme == "suborno-silk") return ThemeId::Silk;
  return ThemeId::Default;
}

std::string CoreShortcut(LayoutShortcut shortcut) {
  switch (shortcut) {
    case LayoutShortcut::F1: return "F1";
    case LayoutShortcut::F2: return "F2";
    case LayoutShortcut::F3: return "F3";
    case LayoutShortcut::F4: return "F4";
    case LayoutShortcut::F10: return "F10";
    case LayoutShortcut::F12: return "F12";
    case LayoutShortcut::CtrlSpace: return "Ctrl+Space";
    case LayoutShortcut::AltShift: return "Alt+Shift";
    case LayoutShortcut::WinSpace: return "Win+Space";
    case LayoutShortcut::CtrlAltB:
    default: return {};
  }
}

LayoutShortcut LegacyShortcut(std::string_view shortcut) {
  if (shortcut == "F1") return LayoutShortcut::F1;
  if (shortcut == "F2") return LayoutShortcut::F2;
  if (shortcut == "F3") return LayoutShortcut::F3;
  if (shortcut == "F4") return LayoutShortcut::F4;
  if (shortcut == "F12") return LayoutShortcut::F12;
  if (shortcut == "Ctrl+Space") return LayoutShortcut::CtrlSpace;
  if (shortcut == "Alt+Shift") return LayoutShortcut::AltShift;
  if (shortcut == "Win+Space") return LayoutShortcut::WinSpace;
  return LayoutShortcut::F10;
}

void ApplyCoreSettings(const suborno::settings::EngineSettings& core, SettingsState& legacy) {
  legacy.imeEnabled = core.active_layout_id != "english";
  legacy.coreLayoutId = legacy.imeEnabled ? core.active_layout_id
                                           : core.general.last_bangla_layout_id;
  legacy.currentLayout = LegacyLayoutId(legacy.coreLayoutId);
  legacy.phoneticAutoCorrect = core.phonetic_correction;
  legacy.typingStyle = core.typing_style == "traditional" ? TypingStyle::Traditional
                                                           : TypingStyle::Normal;
  legacy.rememberLastLayout = core.general.remember_last_input_layout;
  legacy.switchingMode = core.general.switching_mode
                             == suborno::settings::SwitchingMode::global
                         ? SwitchingMode::Global
                         : SwitchingMode::PerApp;
  legacy.theme = LegacyThemeId(core.ui.theme_id);
  legacy.showCandidateWindow = core.ui.show_candidate_window;
  legacy.nextWordPrediction = core.ui.next_word_prediction_enabled;
  legacy.orientation = core.ui.candidate_orientation
                           == suborno::settings::CandidateOrientation::horizontal
                       ? CandidateOrientation::Horizontal
                       : CandidateOrientation::Vertical;
  legacy.fixedHeight = core.ui.candidate_fixed_height;
  legacy.useOsDefaultBanglaFont = core.ui.use_os_default_bangla_font;
  legacy.enableSlidingEffect = core.ui.enable_sliding_effect;
  legacy.followMousePointer = core.ui.follow_mouse_pointer_if_caret_tracking_fails;
  legacy.rememberTopbarPosition = core.topbar.remember_position;
  legacy.topbarVisible = core.general.last_ui_mode == "topbar";
  legacy.topbarX = core.topbar.position_x;
  legacy.topbarY = core.topbar.position_y;
  legacy.enableIdleDimming = core.topbar.idle_dimming_enabled;
  legacy.idleOpacityPercent = static_cast<int32_t>(core.topbar.idle_opacity_percent);
  legacy.idleTimeSeconds = static_cast<int32_t>(core.topbar.idle_time_seconds);
  legacy.layoutShortcut = LegacyShortcut(core.input.layout_switch_shortcut);
  legacy.disableEncodingShortcut = core.input.disable_encoding_shortcut;
  legacy.mapNumpadToBanglaNumbers = core.input.map_numpad_to_bangla_numbers;
  legacy.ignoreCapsLock = core.input.ignore_caps_lock_state_in_bangla;
  legacy.selectCandidateWithNumbers = core.input.select_candidate_using_number_keys;
}

void ApplyLegacySettings(const SettingsState& legacy,
                         suborno::settings::EngineSettings& core) {
  const std::string selectedLayout =
      !legacy.coreLayoutId.empty() && LegacyLayoutMatches(legacy.coreLayoutId, legacy.currentLayout)
          ? legacy.coreLayoutId
          : CoreLayoutId(legacy.currentLayout);
  core.active_layout_id = legacy.imeEnabled ? selectedLayout : "english";
  core.general.last_bangla_layout_id = selectedLayout;
  core.general.remember_last_input_layout = legacy.rememberLastLayout;
  core.general.switching_mode = legacy.switchingMode == SwitchingMode::Global
                                    ? suborno::settings::SwitchingMode::global
                                    : suborno::settings::SwitchingMode::per_application_window;
  core.general.last_ui_mode = legacy.topbarVisible ? "topbar" : "tray";
  core.phonetic_correction = legacy.phoneticAutoCorrect;
  core.typing_style = legacy.typingStyle == TypingStyle::Traditional ? "traditional" : "normal";
  core.ui.theme_id = CoreThemeId(legacy.theme);
  core.ui.show_candidate_window = legacy.showCandidateWindow;
  core.ui.next_word_prediction_enabled = legacy.nextWordPrediction;
  core.ui.candidate_orientation = legacy.orientation == CandidateOrientation::Horizontal
                                      ? suborno::settings::CandidateOrientation::horizontal
                                      : suborno::settings::CandidateOrientation::vertical;
  core.ui.candidate_fixed_height = legacy.fixedHeight;
  core.ui.use_os_default_bangla_font = legacy.useOsDefaultBanglaFont;
  core.ui.enable_sliding_effect = legacy.enableSlidingEffect;
  core.ui.follow_mouse_pointer_if_caret_tracking_fails = legacy.followMousePointer;
  core.topbar.remember_position = legacy.rememberTopbarPosition;
  core.topbar.position_x = legacy.topbarX;
  core.topbar.position_y = legacy.topbarY;
  core.topbar.idle_dimming_enabled = legacy.enableIdleDimming;
  core.topbar.idle_opacity_percent = static_cast<uint32_t>(legacy.idleOpacityPercent);
  core.topbar.idle_time_seconds = static_cast<uint32_t>(legacy.idleTimeSeconds);
  const std::string shortcut = CoreShortcut(legacy.layoutShortcut);
  if (!shortcut.empty()) core.input.layout_switch_shortcut = shortcut;
  core.input.disable_encoding_shortcut = legacy.disableEncodingShortcut;
  core.input.map_numpad_to_bangla_numbers = legacy.mapNumpadToBanglaNumbers;
  core.input.ignore_caps_lock_state_in_bangla = legacy.ignoreCapsLock;
  core.input.select_candidate_using_number_keys = legacy.selectCandidateWithNumbers;
}

}  // namespace

SettingsState SettingsStore::Load() {
  SettingsState st;
  RegKey key;
  const bool hasLegacySettings =
      key.Open(HKEY_CURRENT_USER, SUBORNO_REG_KEY, KEY_READ) == ERROR_SUCCESS;
  if (hasLegacySettings) {

  auto readBool = [&](const wchar_t* name, bool& target) {
    DWORD dw = 0;
    if (key.QueryDword(name, dw) == ERROR_SUCCESS) {
      target = (dw != 0);
    }
  };
  auto readInt = [&](const wchar_t* name, int32_t& target) {
    DWORD dw = 0;
    if (key.QueryDword(name, dw) == ERROR_SUCCESS) {
      target = static_cast<int32_t>(dw);
    }
  };

  readBool(L"PhoneticCorrection", st.phoneticAutoCorrect);
  readBool(L"ImeEnabled", st.imeEnabled);

  DWORD dw = 0;
  if (key.QueryDword(L"TypingStyle", dw) == ERROR_SUCCESS) {
    st.typingStyle = (dw == 1) ? TypingStyle::Traditional : TypingStyle::Normal;
  }
  if (key.QueryDword(L"CurrentLayout", dw) == ERROR_SUCCESS) {
    switch (dw) {
      case 1: st.currentLayout = LayoutId::BornoPhonetic; break;
      case 2: st.currentLayout = LayoutId::Khipro; break;
      case 3: st.currentLayout = LayoutId::AvroPhonetic; break;
      case 5: st.currentLayout = LayoutId::National; break;
      case 6: st.currentLayout = LayoutId::Probhat; break;
      default: break;
    }
  }
  std::wstring enabledCsv;
  if (key.QueryString(L"EnabledLayouts", enabledCsv) == ERROR_SUCCESS && !enabledCsv.empty()) {
    st.enabledLayouts = ParseEnabledLayouts(enabledCsv);
  }

  // General tab
  readBool(L"RememberLastLayout", st.rememberLastLayout);
  if (key.QueryDword(L"StartAs", dw) == ERROR_SUCCESS) {
    st.startAs = static_cast<StartAsMode>(dw);
  }
  if (key.QueryDword(L"SwitchingMode", dw) == ERROR_SUCCESS) {
    st.switchingMode = static_cast<SwitchingMode>(dw);
  }

  // Interface tab
  if (key.QueryDword(L"Theme", dw) == ERROR_SUCCESS) {
    st.theme = static_cast<ThemeId>(dw);
  }
  readBool(L"ShowCandidateWindow", st.showCandidateWindow);
  readBool(L"NextWordPrediction", st.nextWordPrediction);
  if (key.QueryDword(L"Orientation", dw) == ERROR_SUCCESS) {
    st.orientation = static_cast<CandidateOrientation>(dw);
  }
  readBool(L"FixedHeight", st.fixedHeight);
  readBool(L"UseOsDefaultBanglaFont", st.useOsDefaultBanglaFont);
  readBool(L"EnableSlidingEffect", st.enableSlidingEffect);
  readBool(L"FollowMousePointer", st.followMousePointer);
  readBool(L"RememberTopbarPosition", st.rememberTopbarPosition);

  // Topbar tab
  readBool(L"TopbarVisible", st.topbarVisible);
  readInt(L"TopbarX", st.topbarX);
  readInt(L"TopbarY", st.topbarY);
  readBool(L"EnableIdleDimming", st.enableIdleDimming);
  readInt(L"IdleOpacityPercent", st.idleOpacityPercent);
  readInt(L"IdleTimeSeconds", st.idleTimeSeconds);

  // Input tab
  if (key.QueryDword(L"LayoutShortcut", dw) == ERROR_SUCCESS) {
    st.layoutShortcut = static_cast<LayoutShortcut>(dw);
  }
  readBool(L"DisableEncodingShortcut", st.disableEncodingShortcut);
  readBool(L"MapNumpadToBanglaNumbers", st.mapNumpadToBanglaNumbers);
  readBool(L"ChangeLocaleToBnBD", st.changeLocaleToBnBD);
  readBool(L"IgnoreCapsLock", st.ignoreCapsLock);
  readBool(L"SelectCandidateWithNumbers", st.selectCandidateWithNumbers);

  }

  // The production TSF engine consumes settings.ini rather than legacy
  // registry values. Prefer the validated file whenever one already exists.
  const std::filesystem::path corePath = GetCoreSettingsPath();
  if (!corePath.empty()) {
    const suborno::settings::SettingsLoadResult coreResult =
        suborno::settings::SettingsStore(corePath).load();
    if (coreResult.status == suborno::settings::SettingsStatus::ok
        && coreResult.file_existed) {
      ApplyCoreSettings(coreResult.settings, st);
    }
  }

  ClampSettings(st);
  return st;
}

bool SettingsStore::Save(const SettingsState& stateIn) {
  SettingsState state = stateIn;
  ClampSettings(state);

  RegKey key;
  if (key.Create(HKEY_CURRENT_USER, SUBORNO_REG_KEY, KEY_READ | KEY_WRITE) != ERROR_SUCCESS) {
    return false;
  }
  bool ok = true;
  auto writeBool = [&](const wchar_t* name, bool val) {
    ok &= (key.SetDword(name, val ? 1u : 0u) == ERROR_SUCCESS);
  };
  auto writeDword = [&](const wchar_t* name, DWORD val) {
    ok &= (key.SetDword(name, val) == ERROR_SUCCESS);
  };

  writeBool(L"PhoneticCorrection", state.phoneticAutoCorrect);
  writeDword(L"TypingStyle", static_cast<DWORD>(state.typingStyle));
  writeBool(L"ImeEnabled", state.imeEnabled);
  writeDword(L"CurrentLayout", static_cast<DWORD>(state.currentLayout));
  ok &= (key.SetString(L"EnabledLayouts", FormatEnabledLayouts(state.enabledLayouts)) == ERROR_SUCCESS);

  // General tab
  writeBool(L"RememberLastLayout", state.rememberLastLayout);
  writeDword(L"StartAs", static_cast<DWORD>(state.startAs));
  writeDword(L"SwitchingMode", static_cast<DWORD>(state.switchingMode));

  // Interface tab
  writeDword(L"Theme", static_cast<DWORD>(state.theme));
  writeBool(L"ShowCandidateWindow", state.showCandidateWindow);
  writeBool(L"NextWordPrediction", state.nextWordPrediction);
  writeDword(L"Orientation", static_cast<DWORD>(state.orientation));
  writeBool(L"FixedHeight", state.fixedHeight);
  writeBool(L"UseOsDefaultBanglaFont", state.useOsDefaultBanglaFont);
  writeBool(L"EnableSlidingEffect", state.enableSlidingEffect);
  writeBool(L"FollowMousePointer", state.followMousePointer);
  writeBool(L"RememberTopbarPosition", state.rememberTopbarPosition);

  // Topbar tab
  writeBool(L"TopbarVisible", state.topbarVisible);
  writeDword(L"TopbarX", static_cast<DWORD>(state.topbarX));
  writeDword(L"TopbarY", static_cast<DWORD>(state.topbarY));
  writeBool(L"EnableIdleDimming", state.enableIdleDimming);
  writeDword(L"IdleOpacityPercent", static_cast<DWORD>(state.idleOpacityPercent));
  writeDword(L"IdleTimeSeconds", static_cast<DWORD>(state.idleTimeSeconds));

  // Input tab
  writeDword(L"LayoutShortcut", static_cast<DWORD>(state.layoutShortcut));
  writeBool(L"DisableEncodingShortcut", state.disableEncodingShortcut);
  writeBool(L"MapNumpadToBanglaNumbers", state.mapNumpadToBanglaNumbers);
  writeBool(L"ChangeLocaleToBnBD", state.changeLocaleToBnBD);
  writeBool(L"IgnoreCapsLock", state.ignoreCapsLock);
  writeBool(L"SelectCandidateWithNumbers", state.selectCandidateWithNumbers);

  // Persist the same user choices through the file store consumed by TSF.
  // Fields without a legacy UI control are retained from the existing file.
  const std::filesystem::path corePath = GetCoreSettingsPath();
  bool coreOk = false;
  if (!corePath.empty()) {
    suborno::settings::SettingsStore coreStore(corePath);
    const suborno::settings::SettingsLoadResult loaded = coreStore.load();
    if (loaded.status == suborno::settings::SettingsStatus::ok) {
      suborno::settings::EngineSettings core = loaded.settings;
      ApplyLegacySettings(state, core);
      coreOk = coreStore.save(core) == suborno::settings::SettingsStatus::ok;
    }
  }

  return ok && coreOk;
}

bool SettingsStore::SetStartWithWindows(bool enabled) {
  const std::filesystem::path corePath = GetCoreSettingsPath();
  if (corePath.empty()) return false;
  suborno::settings::SettingsStore coreStore(corePath);
  const suborno::settings::SettingsLoadResult loaded = coreStore.load();
  if (loaded.status != suborno::settings::SettingsStatus::ok) return false;
  suborno::settings::EngineSettings core = loaded.settings;
  core.general.start_with_windows = enabled;
  return coreStore.save(core) == suborno::settings::SettingsStatus::ok;
}

void SettingsStore::NotifySettingsChanged() {
  // RegisterWindowMessageW is intentionally called outside DllMain/loader lock.
  // Function-local static initialization is thread-safe under C++11 and later.
  static const UINT settingsChangedMessage =
      RegisterWindowMessageW(SUBORNO_SYNC_MSG_NAME);
  if (settingsChangedMessage != 0) {
    SendNotifyMessageW(HWND_BROADCAST, settingsChangedMessage, 0, 0);
  }
}

std::unordered_map<std::string, std::string> SettingsStore::LoadLearntChoices() {
  std::unordered_map<std::string, std::string> out;
  const std::wstring dir = GetUserSubornoDir();
  if (dir.empty()) return out;
  const std::filesystem::path path = std::filesystem::path(dir) / L"learnt_choices.tsv";
  std::ifstream in(path, std::ios::binary);
  if (!in.is_open()) return out;
  std::string line;
  while (std::getline(in, line)) {
    const size_t tab = line.find('\t');
    if (tab != std::string::npos && tab > 0 && tab + 1 < line.size()) {
      out[line.substr(0, tab)] = line.substr(tab + 1);
    }
  }
  return out;
}

void SettingsStore::SaveLearntChoice(const std::string& rawKeysUtf8, const std::string& chosenUtf8) {
  if (rawKeysUtf8.empty() || chosenUtf8.empty()) return;
  auto map = LoadLearntChoices();
  map[rawKeysUtf8] = chosenUtf8;
  const std::wstring dir = GetUserSubornoDir();
  if (dir.empty()) return;
  const std::filesystem::path path = std::filesystem::path(dir) / L"learnt_choices.tsv";
  std::ofstream out(path, std::ios::binary | std::ios::trunc);
  if (!out.is_open()) return;
  for (const auto& [k, v] : map) {
    out << k << '\t' << v << '\n';
  }
}

void SettingsStore::ClearLearntWords() {
  const std::wstring dir = GetUserSubornoDir();
  if (!dir.empty()) {
    DeleteFileW((dir + L"\\learnt_words.tsv").c_str());
  }
}

void SettingsStore::ClearCandidateChoices() {
  const std::wstring dir = GetUserSubornoDir();
  if (!dir.empty()) {
    DeleteFileW((dir + L"\\learnt_choices.tsv").c_str());
  }
}

}  // namespace suborno::tsf
