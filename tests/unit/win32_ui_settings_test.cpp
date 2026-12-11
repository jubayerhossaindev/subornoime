#include "suborno/core/win32_ui_settings.hpp"

#include <filesystem>
#include <gtest/gtest.h>

#include "suborno/settings/settings.hpp"

TEST(Win32UiSettingsStoreTest, RoundTripsNativeUiValuesWithoutLosingCoreOnlySettings) {
    const std::filesystem::path path =
        std::filesystem::temp_directory_path() / "suborno_win32_ui_settings_bridge_test.conf";
    std::filesystem::remove(path);

    suborno::settings::SettingsStore settings_store(path);
    suborno::settings::EngineSettings original;
    original.active_layout_id = "english";
    original.general.last_bangla_layout_id = "suborno-smart";
    original.general.start_with_windows = true;
    original.general.remember_last_input_layout = false;
    original.candidate_limit = 23;
    original.learning_enabled = false;
    original.ui.language = "bn";
    original.ui.font_family = "Noto Sans Bengali";
    original.input.preferred_encoding = suborno::settings::TextEncoding::ansi;
    ASSERT_EQ(settings_store.save(original), suborno::settings::SettingsStatus::ok);

    const auto loaded = suborno::core::Win32UiSettingsStore::load(path);
    ASSERT_TRUE(loaded.ok);
    ASSERT_TRUE(loaded.file_existed);
    EXPECT_FALSE(loaded.settings.ime_enabled);
    EXPECT_EQ(loaded.settings.layout_id, "suborno-smart");

    auto ui = loaded.settings;
    ui.ime_enabled = true;
    ui.layout_id = "avro-phonetic";
    ui.last_bangla_layout_id = "avro-phonetic";
    ui.theme_id = "suborno-glass";
    ui.next_word_prediction = true;
    ui.layout_switch_shortcut = "Alt+Shift";
    ASSERT_TRUE(suborno::core::Win32UiSettingsStore::save(path, ui));
    ASSERT_TRUE(suborno::core::Win32UiSettingsStore::set_start_with_windows(path, false));

    const auto saved = settings_store.load();
    ASSERT_EQ(saved.status, suborno::settings::SettingsStatus::ok);
    EXPECT_EQ(saved.settings.active_layout_id, "avro-phonetic");
    EXPECT_EQ(saved.settings.general.last_bangla_layout_id, "avro-phonetic");
    EXPECT_FALSE(saved.settings.general.start_with_windows);
    EXPECT_EQ(saved.settings.candidate_limit, 23U);
    EXPECT_FALSE(saved.settings.learning_enabled);
    EXPECT_EQ(saved.settings.ui.language, "bn");
    EXPECT_EQ(saved.settings.ui.font_family, "Noto Sans Bengali");
    EXPECT_EQ(saved.settings.ui.theme_id, "suborno-glass");
    EXPECT_TRUE(saved.settings.ui.next_word_prediction_enabled);
    EXPECT_EQ(saved.settings.input.layout_switch_shortcut, "Alt+Shift");
    EXPECT_EQ(saved.settings.input.preferred_encoding, suborno::settings::TextEncoding::ansi);

    std::filesystem::remove(path);
}

TEST(Win32UiSettingsStoreTest, ReportsFirstLaunchWithoutPretendingAFileExists) {
    const std::filesystem::path path =
        std::filesystem::temp_directory_path() / "suborno_win32_ui_settings_first_launch_test.conf";
    std::filesystem::remove(path);

    const auto loaded = suborno::core::Win32UiSettingsStore::load(path);
    EXPECT_TRUE(loaded.ok);
    EXPECT_FALSE(loaded.file_existed);

    std::filesystem::remove(path);
}
