// SPDX-License-Identifier: MIT
// Shared process-wide settings bridge for the compatibility phonetic engines.
#pragma once

#include <string>

namespace compat {

void set_phonetic_correction(bool enabled) noexcept;
bool get_phonetic_correction() noexcept;

// Bundled-asset override path injected by the application and test harness.
std::wstring& khipro_spec_override();
void set_khipro_spec_override(const std::wstring& path);

}  // namespace compat
