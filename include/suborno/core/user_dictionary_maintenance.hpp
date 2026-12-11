// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <filesystem>

namespace suborno::core {

/// Operations that mutate user-owned learning data in the canonical dictionary DB.
class UserDictionaryMaintenance final {
  public:
    [[nodiscard]] static bool clear_learnt_words(
        const std::filesystem::path& dictionary_path) noexcept;
    [[nodiscard]] static bool clear_candidate_choices(
        const std::filesystem::path& dictionary_path) noexcept;
};

}  // namespace suborno::core
