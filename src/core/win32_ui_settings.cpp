// SPDX-License-Identifier: GPL-3.0-or-later

#include "suborno/core/win32_ui_settings.hpp"

#include "suborno/settings/settings.hpp"

namespace suborno::core {
namespace {

void copy_from_core(const settings::EngineSettings& source, Win32UiSettings& target) {
    target.ime_enabled = source.active_layout_id != "english";
    target.last_bangla_layout_id = source.general.last_bangla_layout_id;
    target.layout_id = target.ime_enabled ? source.active_layout_id
                                          : source.general.last_bangla_layout_id;
    target.remember_last_layout = source.general.remember_last_input_layout;
    target.global_switching =
        source.general.switching_mode == settings::SwitchingMode::global;
    target.phonetic_autocorrect = source.phonetic_correction;
    target.typing_style = source.typing_style;
    target.theme_id = source.ui.theme_id;
    target.show_candidate_window = source.ui.show_candidate_window;
    target.next_word_prediction = source.ui.next_word_prediction_enabled;
    target.candidate_horizontal =
        source.ui.candidate_orientation == settings::CandidateOrientation::horizontal;
    target.candidate_fixed_height = source.ui.candidate_fixed_height;
    target.use_os_default_bangla_font = source.ui.use_os_default_bangla_font;
    target.enable_sliding_effect = source.ui.enable_sliding_effect;
    target.follow_mouse_pointer = source.ui.follow_mouse_pointer_if_caret_tracking_fails;
    target.remember_topbar_position = source.topbar.remember_position;
    target.topbar_visible = source.general.last_ui_mode == "topbar";
    target.topbar_x = source.topbar.position_x;
    target.topbar_y = source.topbar.position_y;
    target.idle_dimming_enabled = source.topbar.idle_dimming_enabled;
    target.idle_opacity_percent = source.topbar.idle_opacity_percent;
    target.idle_time_seconds = source.topbar.idle_time_seconds;
    target.layout_switch_shortcut = source.input.layout_switch_shortcut;
    target.disable_encoding_shortcut = source.input.disable_encoding_shortcut;
    target.map_numpad_to_bangla_numbers = source.input.map_numpad_to_bangla_numbers;
    target.ignore_caps_lock = source.input.ignore_caps_lock_state_in_bangla;
    target.select_candidate_using_number_keys =
        source.input.select_candidate_using_number_keys;
}

void copy_to_core(const Win32UiSettings& source, settings::EngineSettings& target) {
    const std::string selected_layout = source.layout_id.empty()
                                            ? source.last_bangla_layout_id
                                            : source.layout_id;
    target.active_layout_id = source.ime_enabled ? selected_layout : "english";
    target.general.last_bangla_layout_id = source.last_bangla_layout_id.empty()
                                               ? selected_layout
                                               : source.last_bangla_layout_id;
    target.general.remember_last_input_layout = source.remember_last_layout;
    target.general.switching_mode =
        source.global_switching ? settings::SwitchingMode::global
                                : settings::SwitchingMode::per_application_window;
    target.general.last_ui_mode = source.topbar_visible ? "topbar" : "tray";
    target.phonetic_correction = source.phonetic_autocorrect;
    target.typing_style = source.typing_style;
    target.ui.theme_id = source.theme_id;
    target.ui.show_candidate_window = source.show_candidate_window;
    target.ui.next_word_prediction_enabled = source.next_word_prediction;
    target.ui.candidate_orientation =
        source.candidate_horizontal ? settings::CandidateOrientation::horizontal
                                    : settings::CandidateOrientation::vertical;
    target.ui.candidate_fixed_height = source.candidate_fixed_height;
    target.ui.use_os_default_bangla_font = source.use_os_default_bangla_font;
    target.ui.enable_sliding_effect = source.enable_sliding_effect;
    target.ui.follow_mouse_pointer_if_caret_tracking_fails = source.follow_mouse_pointer;
    target.topbar.remember_position = source.remember_topbar_position;
    target.topbar.position_x = source.topbar_x;
    target.topbar.position_y = source.topbar_y;
    target.topbar.idle_dimming_enabled = source.idle_dimming_enabled;
    target.topbar.idle_opacity_percent = source.idle_opacity_percent;
    target.topbar.idle_time_seconds = source.idle_time_seconds;
    if (!source.layout_switch_shortcut.empty()) {
        target.input.layout_switch_shortcut = source.layout_switch_shortcut;
    }
    target.input.disable_encoding_shortcut = source.disable_encoding_shortcut;
    target.input.map_numpad_to_bangla_numbers = source.map_numpad_to_bangla_numbers;
    target.input.ignore_caps_lock_state_in_bangla = source.ignore_caps_lock;
    target.input.select_candidate_using_number_keys = source.select_candidate_using_number_keys;
}

}  // namespace

Win32UiSettingsLoadResult Win32UiSettingsStore::load(
    const std::filesystem::path& settings_path) noexcept {
    Win32UiSettingsLoadResult result;
    if (settings_path.empty()) {
        return result;
    }
    try {
        settings::SettingsStore store(settings_path);
        const settings::SettingsLoadResult loaded = store.load();
        if (loaded.status != settings::SettingsStatus::ok) {
            return result;
        }
        copy_from_core(loaded.settings, result.settings);
        result.file_existed = loaded.file_existed;
        result.ok = true;
    } catch (...) {
        return {};
    }
    return result;
}

bool Win32UiSettingsStore::save(const std::filesystem::path& settings_path,
                                const Win32UiSettings& ui_settings) noexcept {
    if (settings_path.empty()) {
        return false;
    }
    try {
        settings::SettingsStore store(settings_path);
        const settings::SettingsLoadResult loaded = store.load();
        if (loaded.status != settings::SettingsStatus::ok) {
            return false;
        }
        settings::EngineSettings settings = loaded.settings;
        copy_to_core(ui_settings, settings);
        return store.save(settings) == settings::SettingsStatus::ok;
    } catch (...) {
        return false;
    }
}

bool Win32UiSettingsStore::set_start_with_windows(
    const std::filesystem::path& settings_path, bool enabled) noexcept {
    if (settings_path.empty()) {
        return false;
    }
    try {
        settings::SettingsStore store(settings_path);
        const settings::SettingsLoadResult loaded = store.load();
        if (loaded.status != settings::SettingsStatus::ok) {
            return false;
        }
        settings::EngineSettings settings = loaded.settings;
        settings.general.start_with_windows = enabled;
        return store.save(settings) == settings::SettingsStatus::ok;
    } catch (...) {
        return false;
    }
}

}  // namespace suborno::core
