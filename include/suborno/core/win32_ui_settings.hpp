// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <cstdint>
#include <filesystem>
#include <string>

namespace suborno::core {

/// Stable, UI-neutral settings snapshot used by the native Win32 host.
/// Values not exposed by that host remain owned by the core SettingsStore.
struct Win32UiSettings {
    bool ime_enabled{true};
    std::string layout_id{"suborno-phonetic"};
    std::string last_bangla_layout_id{"suborno-phonetic"};
    bool remember_last_layout{true};
    bool global_switching{false};
    bool phonetic_autocorrect{true};
    std::string typing_style{"normal"};
    std::string theme_id{"suborno-dark"};
    bool show_candidate_window{true};
    bool next_word_prediction{false};
    bool candidate_horizontal{false};
    bool candidate_fixed_height{true};
    bool use_os_default_bangla_font{true};
    bool enable_sliding_effect{true};
    bool follow_mouse_pointer{true};
    bool remember_topbar_position{true};
    bool topbar_visible{true};
    std::int32_t topbar_x{-1};
    std::int32_t topbar_y{-1};
    bool idle_dimming_enabled{false};
    std::uint32_t idle_opacity_percent{50};
    std::uint32_t idle_time_seconds{10};
    std::string layout_switch_shortcut;
    bool disable_encoding_shortcut{false};
    bool map_numpad_to_bangla_numbers{true};
    bool ignore_caps_lock{false};
    bool select_candidate_using_number_keys{true};
};

struct Win32UiSettingsLoadResult {
    bool ok{false};
    bool file_existed{false};
    Win32UiSettings settings;
};

/// Maps the legacy desktop UI to the canonical settings.ini store without
/// allowing platform code to depend on the settings module directly.
class Win32UiSettingsStore final {
  public:
    [[nodiscard]] static Win32UiSettingsLoadResult load(
        const std::filesystem::path& settings_path) noexcept;
    [[nodiscard]] static bool save(const std::filesystem::path& settings_path,
                                   const Win32UiSettings& ui_settings) noexcept;
    [[nodiscard]] static bool set_start_with_windows(
        const std::filesystem::path& settings_path, bool enabled) noexcept;
};

}  // namespace suborno::core
