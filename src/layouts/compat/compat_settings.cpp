// SPDX-License-Identifier: GPL-3.0-or-later
// Single storage definition for compatibility settings shared by all modules.
#include "compat_settings.hpp"

#include <atomic>
#include <string>

namespace compat {
namespace {

std::atomic_bool phonetic_correction_enabled{true};
std::wstring khipro_spec_path;

}  // namespace

void set_phonetic_correction(bool enabled) noexcept {
    phonetic_correction_enabled.store(enabled, std::memory_order_relaxed);
}

bool get_phonetic_correction() noexcept {
    return phonetic_correction_enabled.load(std::memory_order_relaxed);
}

std::wstring& khipro_spec_override() {
    return khipro_spec_path;
}

void set_khipro_spec_override(const std::wstring& path) {
    khipro_spec_path = path;
}

}  // namespace compat
