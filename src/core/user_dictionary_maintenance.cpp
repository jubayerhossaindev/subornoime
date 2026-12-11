// SPDX-License-Identifier: GPL-3.0-or-later

#include "suborno/core/user_dictionary_maintenance.hpp"

#include <string>
#include <system_error>

#include "suborno/dictionary/dictionary.hpp"

namespace suborno::core {
namespace {

bool clear_dictionary(const std::filesystem::path& dictionary_path,
                      bool clear_all_learning) noexcept {
    if (dictionary_path.empty()) {
        return false;
    }
    std::error_code filesystem_error;
    const bool exists = std::filesystem::exists(dictionary_path, filesystem_error);
    if (filesystem_error) {
        return false;
    }
    if (!exists) {
        return true;
    }
    try {
        const std::u8string path_utf8 = dictionary_path.u8string();
        const std::string path(
            reinterpret_cast<const char*>(path_utf8.data()), path_utf8.size());
        dictionary::Dictionary user_dictionary(path);
        if (clear_all_learning) {
            user_dictionary.clear_user_entries();
        } else {
            user_dictionary.clear_candidate_choices();
        }
        return true;
    } catch (...) {
        return false;
    }
}

}  // namespace

bool UserDictionaryMaintenance::clear_learnt_words(
    const std::filesystem::path& dictionary_path) noexcept {
    return clear_dictionary(dictionary_path, true);
}

bool UserDictionaryMaintenance::clear_candidate_choices(
    const std::filesystem::path& dictionary_path) noexcept {
    return clear_dictionary(dictionary_path, false);
}

}  // namespace suborno::core
