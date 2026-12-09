#include "tsf_profiles.hpp"

#include <array>
#include <msctf.h>
#include <string>
#include <wil/com.h>

namespace suborno::platform::windows::registration {
namespace {

class ComApartment final {
  public:
    HRESULT initialize() noexcept {
        const HRESULT result = ::CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
        initialized_ = SUCCEEDED(result);
        return result == RPC_E_CHANGED_MODE ? S_OK : result;
    }

    ~ComApartment() {
        if (initialized_) {
            ::CoUninitialize();
        }
    }

  private:
    bool initialized_ = false;
};

HRESULT create_profiles(wil::com_ptr<ITfInputProcessorProfiles>& profiles) {
    return ::CoCreateInstance(CLSID_TF_InputProcessorProfiles,
                              nullptr,
                              CLSCTX_INPROC_SERVER,
                              IID_PPV_ARGS(profiles.put()));
}

HRESULT create_category_manager(wil::com_ptr<ITfCategoryMgr>& categories) {
    return ::CoCreateInstance(
        CLSID_TF_CategoryMgr, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(categories.put()));
}

HRESULT register_required_categories(REFCLSID class_id) {
    wil::com_ptr<ITfCategoryMgr> categories;
    HRESULT result = create_category_manager(categories);
    if (FAILED(result)) {
        return result;
    }

    // Advertise only capabilities that SubornoTextService actually implements.
    constexpr std::array<GUID, 4> required_categories{
        GUID_TFCAT_TIP_KEYBOARD,
        GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
        GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
        GUID_TFCAT_TIPCAP_INPUTMODECOMPARTMENT,
    };
    for (const GUID& category : required_categories) {
        result = categories->RegisterCategory(class_id, category, class_id);
        if (FAILED(result)) {
            return result;
        }
    }

    // These are capability hints used by modern Windows hosts. They are
    // advisory; registration must still work on hosts that reject either hint.
    (void)categories->RegisterCategory(
        class_id, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, class_id);
    (void)categories->RegisterCategory(
        class_id, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, class_id);
    return S_OK;
}

}  // namespace

HRESULT register_tsf_profiles(REFCLSID class_id,
                              LANGID language_id,
                              std::span<const TsfProfileRegistration> profiles_to_register,
                              std::wstring_view icon_path) {
    if (profiles_to_register.empty() || icon_path.empty()) {
        return E_INVALIDARG;
    }

    for (std::size_t index = 0; index < profiles_to_register.size(); ++index) {
        const TsfProfileRegistration& current = profiles_to_register[index];
        if (current.description.empty()) {
            return E_INVALIDARG;
        }
        for (std::size_t previous = 0; previous < index; ++previous) {
            if (::IsEqualGUID(current.profile_id, profiles_to_register[previous].profile_id)) {
                return E_INVALIDARG;
            }
        }
    }

    const std::wstring terminated_icon_path(icon_path);
    ComApartment apartment;
    HRESULT result = apartment.initialize();
    if (FAILED(result)) {
        return result;
    }

    wil::com_ptr<ITfInputProcessorProfiles> profiles;
    result = create_profiles(profiles);
    if (FAILED(result)) {
        return result;
    }

    result = profiles->Register(class_id);
    if (FAILED(result)) {
        return result;
    }

    for (const TsfProfileRegistration& profile : profiles_to_register) {
        const std::wstring description(profile.description);
        result = profiles->AddLanguageProfile(
            class_id,
            language_id,
            profile.profile_id,
            description.c_str(),
            static_cast<ULONG>(description.size()),
            terminated_icon_path.c_str(),
            static_cast<ULONG>(terminated_icon_path.size()),
            0);
        if (FAILED(result)) {
            (void)profiles->Unregister(class_id);
            return result;
        }

        result = profiles->EnableLanguageProfile(class_id, language_id, profile.profile_id, TRUE);
        if (FAILED(result)) {
            (void)profiles->Unregister(class_id);
            return result;
        }
    }

    result = register_required_categories(class_id);
    if (FAILED(result)) {
        (void)profiles->Unregister(class_id);
        return result;
    }

    return S_OK;
}

HRESULT unregister_tsf_profiles(REFCLSID class_id) {
    ComApartment apartment;
    HRESULT result = apartment.initialize();
    if (FAILED(result)) {
        return result;
    }

    wil::com_ptr<ITfInputProcessorProfiles> profiles;
    result = create_profiles(profiles);
    if (FAILED(result)) {
        return result;
    }

    wil::com_ptr<IEnumGUID> registered_processors;
    result = profiles->EnumInputProcessorInfo(registered_processors.put());
    if (FAILED(result)) {
        return result;
    }

    for (;;) {
        GUID registered_class{};
        ULONG fetched = 0;
        const HRESULT next_result = registered_processors->Next(1, &registered_class, &fetched);
        if (FAILED(next_result)) {
            return next_result;
        }
        if (fetched == 0) {
            return S_OK;
        }
        if (::IsEqualCLSID(registered_class, class_id)) {
            // Unregister removes all language profiles and categories owned by
            // the text service, including legacy bn-BD profile registrations.
            return profiles->Unregister(class_id);
        }
        if (next_result == S_FALSE) {
            return S_OK;
        }
    }
}

}  // namespace suborno::platform::windows::registration
