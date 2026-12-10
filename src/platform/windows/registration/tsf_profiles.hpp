#pragma once

#include <Windows.h>
#include <guiddef.h>

#include <span>
#include <string_view>

namespace suborno::platform::windows::registration {

struct TsfProfileRegistration {
    GUID profile_id;
    std::wstring_view description;
};

HRESULT register_tsf_profiles(REFCLSID class_id,
                              LANGID language_id,
                              std::span<const TsfProfileRegistration> profiles,
                              std::wstring_view icon_path);
HRESULT unregister_tsf_profiles(REFCLSID class_id);

}  // namespace suborno::platform::windows::registration
