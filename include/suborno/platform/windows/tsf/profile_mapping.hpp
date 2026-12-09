#pragma once

#include <Windows.h>

#include <array>
#include <string_view>

#include "suborno/platform/windows/tsf/guids.hpp"

namespace suborno::platform::windows {

// Suborno's input profiles are hosted by the already-installed English (US)
// language. The typing engine emits Bangla; the profile language is only the
// Windows language-bar grouping and does not install a Bengali language pack.
inline constexpr LANGID suborno_profile_language_id =
    MAKELANGID(LANG_ENGLISH, SUBLANG_ENGLISH_US);

struct LayoutProfileMapping {
    const GUID* profile_id;
    std::string_view layout_id;
    std::wstring_view description;
};

inline const std::array<LayoutProfileMapping, 6>& suborno_layout_profiles() noexcept {
    static const std::array<LayoutProfileMapping, 6> profiles{{
        {&GUID_LANGUAGE_PROFILE_SUBORNO_PHONETIC, "suborno-phonetic", L"Suborno - Phonetic"},
        {&GUID_LANGUAGE_PROFILE_SUBORNO_CLASSIC, "suborno-classic", L"Suborno - Classic"},
        {&GUID_LANGUAGE_PROFILE_SUBORNO_SMART, "suborno-smart", L"Suborno - Smart"},
        {&GUID_LANGUAGE_PROFILE_SUBORNO_KHIPRO, "khipro", L"Suborno - Khipro"},
        {&GUID_LANGUAGE_PROFILE_SUBORNO_PROBHAT, "probhat", L"Suborno - Probhat"},
        {&GUID_LANGUAGE_PROFILE_SUBORNO_NATIONAL, "national", L"Suborno - National"},
    }};
    return profiles;
}

inline const LayoutProfileMapping* find_suborno_profile_for_layout(
    std::string_view layout_id) noexcept {
    for (const LayoutProfileMapping& profile : suborno_layout_profiles()) {
        if (profile.layout_id == layout_id) {
            return &profile;
        }
    }
    return nullptr;
}

inline const LayoutProfileMapping* find_suborno_profile_for_guid(REFGUID profile_id) noexcept {
    for (const LayoutProfileMapping& profile : suborno_layout_profiles()) {
        if (::IsEqualGUID(*profile.profile_id, profile_id)) {
            return &profile;
        }
    }
    return nullptr;
}

}  // namespace suborno::platform::windows
