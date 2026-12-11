// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Suborno IME Authors

#include "SettingsStore.h"
#include "Define.h"
#include "Globals.h"
#include "RegKey.h"

#include "suborno/platform/windows/app_paths.hpp"
#include "suborno/core/user_dictionary_maintenance.hpp"
#include "suborno/core/win32_ui_settings.hpp"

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
  return LayoutShortcut::CtrlAltB;
}

void ApplyCoreSettings(const suborno::core::Win32UiSettings& core, SettingsState& legacy) {
  legacy.imeEnabled = core.ime_enabled;
  legacy.coreLayoutId = core.layout_id.empty() ? core.last_bangla_layout_id : core.layout_id;
  legacy.currentLayout = LegacyLayoutId(legacy.coreLayoutId);
  legacy.phoneticAutoCorrect = core.phonetic_autocorrect;
  legacy.typingStyle = core.typing_style == "traditional" ? TypingStyle::Traditional
                                                           : TypingStyle::Normal;
  legacy.rememberLastLayout = core.remember_last_layout;
  legacy.switchingMode = core.global_switching ? SwitchingMode::Global : SwitchingMode::PerApp;
  legacy.theme = LegacyThemeId(core.theme_id);
  legacy.showCandidateWindow = core.show_candidate_window;
  legacy.nextWordPrediction = core.next_word_prediction;
  legacy.orientation =
      core.candidate_horizontal ? CandidateOrientation::Horizontal : CandidateOrientation::Vertical;
  legacy.fixedHeight = core.candidate_fixed_height;
  legacy.useOsDefaultBanglaFont = core.use_os_default_bangla_font;
  legacy.enableSlidingEffect = core.enable_sliding_effect;
  legacy.followMousePointer = core.follow_mouse_pointer;
  legacy.rememberTopbarPosition = core.remember_topbar_position;
  legacy.topbarVisible = core.topbar_visible;
  legacy.topbarX = core.topbar_x;
  legacy.topbarY = core.topbar_y;
  legacy.enableIdleDimming = core.idle_dimming_enabled;
  legacy.idleOpacityPercent = static_cast<int32_t>(core.idle_opacity_percent);
  legacy.idleTimeSeconds = static_cast<int32_t>(core.idle_time_seconds);
  legacy.layoutShortcut = LegacyShortcut(core.layout_switch_shortcut);
  legacy.disableEncodingShortcut = core.disable_encoding_shortcut;
  legacy.mapNumpadToBanglaNumbers = core.map_numpad_to_bangla_numbers;
  legacy.ignoreCapsLock = core.ignore_caps_lock;
  legacy.selectCandidateWithNumbers = core.select_candidate_using_number_keys;
}

void ApplyLegacySettings(const SettingsState& legacy,
                         suborno::core::Win32UiSettings& core) {
  const std::string selectedLayout =
      !legacy.coreLayoutId.empty() && LegacyLayoutMatches(legacy.coreLayoutId, legacy.currentLayout)
          ? legacy.coreLayoutId
          : CoreLayoutId(legacy.currentLayout);
  core.ime_enabled = legacy.imeEnabled;
  core.layout_id = selectedLayout;
  core.last_bangla_layout_id = selectedLayout;
  core.remember_last_layout = legacy.rememberLastLayout;
  core.global_switching = legacy.switchingMode == SwitchingMode::Global;
  core.topbar_visible = legacy.topbarVisible;
  core.phonetic_autocorrect = legacy.phoneticAutoCorrect;
  core.typing_style =
      legacy.typingStyle == TypingStyle::Traditional ? "traditional" : "normal";
  core.theme_id = CoreThemeId(legacy.theme);
  core.show_candidate_window = legacy.showCandidateWindow;
  core.next_word_prediction = legacy.nextWordPrediction;
  core.candidate_horizontal = legacy.orientation == CandidateOrientation::Horizontal;
  core.candidate_fixed_height = legacy.fixedHeight;
  core.use_os_default_bangla_font = legacy.useOsDefaultBanglaFont;
  core.enable_sliding_effect = legacy.enableSlidingEffect;
  core.follow_mouse_pointer = legacy.followMousePointer;
  core.remember_topbar_position = legacy.rememberTopbarPosition;
  core.topbar_x = legacy.topbarX;
  core.topbar_y = legacy.topbarY;
  core.idle_dimming_enabled = legacy.enableIdleDimming;
  core.idle_opacity_percent = static_cast<uint32_t>(legacy.idleOpacityPercent);
  core.idle_time_seconds = static_cast<uint32_t>(legacy.idleTimeSeconds);
  core.layout_switch_shortcut = CoreShortcut(legacy.layoutShortcut);
  core.disable_encoding_shortcut = legacy.disableEncodingShortcut;
  core.map_numpad_to_bangla_numbers = legacy.mapNumpadToBanglaNumbers;
  core.ignore_caps_lock = legacy.ignoreCapsLock;
  core.select_candidate_using_number_keys = legacy.selectCandidateWithNumbers;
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
    const suborno::core::Win32UiSettingsLoadResult coreResult =
        suborno::core::Win32UiSettingsStore::load(corePath);
    if (coreResult.ok && coreResult.file_existed) {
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
  suborno::core::Win32UiSettings core;
  ApplyLegacySettings(state, core);
  const bool coreOk =
      !corePath.empty() && suborno::core::Win32UiSettingsStore::save(corePath, core);

  return ok && coreOk;
}

bool SettingsStore::SetStartWithWindows(bool enabled) {
  const std::filesystem::path corePath = GetCoreSettingsPath();
  return !corePath.empty()
         && suborno::core::Win32UiSettingsStore::set_start_with_windows(corePath, enabled);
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

namespace {

bool DeleteLegacyLearningFile(const wchar_t* fileName) {
  const std::wstring directory = GetUserSubornoDir();
  if (directory.empty()) return true;
  if (DeleteFileW((directory + L"\\" + fileName).c_str()) != FALSE) return true;
  const DWORD error = GetLastError();
  return error == ERROR_FILE_NOT_FOUND || error == ERROR_PATH_NOT_FOUND;
}

bool ClearNativeDictionary(bool clearAllLearning) {
  std::filesystem::path dictionaryPath;
  if (FAILED(suborno::platform::windows::get_user_dictionary_path(dictionaryPath))) {
    return false;
  }
  return clearAllLearning
             ? suborno::core::UserDictionaryMaintenance::clear_learnt_words(dictionaryPath)
             : suborno::core::UserDictionaryMaintenance::clear_candidate_choices(dictionaryPath);
}

}  // namespace

bool SettingsStore::ClearLearntWords() {
  if (!ClearNativeDictionary(true)) return false;
  return DeleteLegacyLearningFile(L"learnt_words.tsv");
}

bool SettingsStore::ClearCandidateChoices() {
  if (!ClearNativeDictionary(false)) return false;
  return DeleteLegacyLearningFile(L"learnt_choices.tsv");
}

}  // namespace suborno::tsf
