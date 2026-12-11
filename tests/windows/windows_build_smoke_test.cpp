#include <Windows.h>
#include <filesystem>
#include <fstream>
#include <gtest/gtest.h>
#include <iterator>
#include <msctf.h>
#include <oleauto.h>
#include <string>
#include <vector>
#include <wil/com.h>
#include <wil/resource.h>

#include "suborno/dictionary/dictionary.hpp"
#include "suborno/platform/windows/app_paths.hpp"
#include "suborno/platform/windows/tsf/candidate_list_ui_element.hpp"
#include "suborno/platform/windows/tsf/guids.hpp"
extern "C" __control_entrypoint(DllExport) HRESULT WINAPI DllCanUnloadNow();
extern "C" _Check_return_ HRESULT WINAPI DllGetClassObject(_In_ REFCLSID class_id,
                                                           _In_ REFIID interface_id,
                                                           _Outptr_ void** object);
extern "C" HRESULT WINAPI DllRegisterServer();
extern "C" HRESULT WINAPI DllUnregisterServer();

namespace {

bool is_process_elevated() noexcept {
    HANDLE token = nullptr;
    if (!::OpenProcessToken(::GetCurrentProcess(), TOKEN_QUERY, &token)) {
        return false;
    }

    TOKEN_ELEVATION elevation{};
    DWORD returned_size = 0;
    const BOOL queried =
        ::GetTokenInformation(token, TokenElevation, &elevation, sizeof(elevation), &returned_size);
    ::CloseHandle(token);
    return queried != FALSE && returned_size == sizeof(elevation) && elevation.TokenIsElevated != 0;
}

class ComApartment final {
  public:
    ComApartment()
        : result_(::CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED)) {}

    ~ComApartment() {
        if (SUCCEEDED(result_)) {
            ::CoUninitialize();
        }
    }

    bool initialized() const noexcept {
        return SUCCEEDED(result_) || result_ == RPC_E_CHANGED_MODE;
    }

  private:
    HRESULT result_;
};

}  // namespace

TEST(WindowsBuildSmokeTest, LoadsTheNativeWindowsModuleTarget) {
    EXPECT_NE(::GetModuleHandleW(L"suborno_windows_tsf.dll"), nullptr);
}

TEST(WindowsUserDataTest, MigratesSettingsAndSqliteDataWithoutReplacingNewerFiles) {
    const std::filesystem::path root =
        std::filesystem::temp_directory_path()
        / (L"SubornoMigration-" + std::to_wstring(::GetCurrentProcessId()) + L"-"
           + std::to_wstring(::GetTickCount64()));
    const std::filesystem::path legacy_directory = root / L"Local";
    const std::filesystem::path user_directory = root / L"Roaming";
    std::error_code filesystem_error;
    std::filesystem::create_directories(legacy_directory, filesystem_error);
    ASSERT_FALSE(filesystem_error);

    const std::filesystem::path legacy_database = legacy_directory / L"dictionary.sqlite3";
    {
        suborno::dictionary::Dictionary dictionary(legacy_database.string());
        dictionary.add_entry("বাংলা", "বাংলা", 3);
    }
    {
        std::ofstream settings(legacy_directory / L"settings.ini", std::ios::binary);
        ASSERT_TRUE(settings.is_open());
        settings << "legacy-settings";
    }

    ASSERT_EQ(
        suborno::platform::windows::prepare_user_data_directory(user_directory, legacy_directory),
        S_OK);
    const auto new_database = user_directory / L"dictionaries" / L"user_candidates.db";
    ASSERT_TRUE(std::filesystem::exists(new_database));
    ASSERT_TRUE(std::filesystem::exists(user_directory / L"dictionaries" / L"suborno_learnt_bn"));
    ASSERT_TRUE(std::filesystem::exists(user_directory / L"layouts"));
    {
        std::ifstream settings(user_directory / L"settings.ini", std::ios::binary);
        ASSERT_TRUE(settings.is_open());
        EXPECT_EQ(std::string(std::istreambuf_iterator<char>(settings), {}), "legacy-settings");
    }

    {
        suborno::dictionary::Dictionary dictionary(new_database.string());
        EXPECT_EQ(dictionary.find_matches("বাংলা"), (std::vector<std::string>{"বাংলা"}));
        dictionary.add_entry("বই", "বই", 1);
    }

    {
        std::ofstream settings(user_directory / L"settings.ini",
                               std::ios::binary | std::ios::trunc);
        ASSERT_TRUE(settings.is_open());
        settings << "new-settings";
    }
    ASSERT_EQ(
        suborno::platform::windows::prepare_user_data_directory(user_directory, legacy_directory),
        S_OK);
    {
        std::ifstream settings(user_directory / L"settings.ini", std::ios::binary);
        ASSERT_TRUE(settings.is_open());
        EXPECT_EQ(std::string(std::istreambuf_iterator<char>(settings), {}), "new-settings");
    }
    {
        suborno::dictionary::Dictionary dictionary(new_database.string());
        EXPECT_EQ(dictionary.find_matches("বই"), (std::vector<std::string>{"বই"}));
    }

    std::filesystem::remove_all(root, filesystem_error);
    EXPECT_FALSE(filesystem_error);
}

TEST(WindowsSharedDataTest, ReportsProgramDataSharedDirectories) {
    std::filesystem::path shared;
    ASSERT_EQ(suborno::platform::windows::get_shared_data_directory(shared), S_OK);
    EXPECT_EQ(shared.filename(), L"Suborno");

    std::filesystem::path assets, fonts, themes, dictionaries, layouts;
    ASSERT_EQ(suborno::platform::windows::get_shared_assets_directory(assets), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_shared_fonts_directory(fonts), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_shared_themes_directory(themes), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_shared_dictionaries_directory(dictionaries), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_shared_layouts_directory(layouts), S_OK);

    EXPECT_EQ(assets, shared / L"assets");
    EXPECT_EQ(fonts, shared / L"assets" / L"fonts");
    EXPECT_EQ(themes, shared / L"assets" / L"themes");
    EXPECT_EQ(dictionaries, shared / L"dictionaries");
    EXPECT_EQ(layouts, shared / L"layouts");
}

TEST(WindowsUserDataPathTest, ReportsRoamingAppDataUserPaths) {
    std::filesystem::path user;
    ASSERT_EQ(suborno::platform::windows::get_user_data_directory(user), S_OK);
    EXPECT_EQ(user.filename(), L"Suborno");

    std::filesystem::path settings, dictionary, user_layouts;
    ASSERT_EQ(suborno::platform::windows::get_user_settings_path(settings), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_user_dictionary_path(dictionary), S_OK);
    ASSERT_EQ(suborno::platform::windows::get_user_layouts_directory(user_layouts), S_OK);

    EXPECT_EQ(settings, user / L"settings.ini");
    EXPECT_EQ(dictionary, user / L"dictionaries" / L"user_candidates.db");
    EXPECT_EQ(user_layouts, user / L"layouts");
}

TEST(WindowsTsfContractTest, CreatesTheTextServiceAndTracksServerLocks) {
    EXPECT_EQ(DllCanUnloadNow(), S_OK);

    wil::com_ptr<IClassFactory> factory;
    ASSERT_EQ(DllGetClassObject(suborno::platform::windows::CLSID_SubornoTextService,
                                IID_IClassFactory,
                                reinterpret_cast<void**>(factory.put())),
              S_OK);
    ASSERT_NE(factory.get(), nullptr);
    EXPECT_EQ(DllCanUnloadNow(), S_FALSE);

    EXPECT_EQ(factory->LockServer(TRUE), S_OK);
    EXPECT_EQ(factory->LockServer(FALSE), S_OK);

    wil::com_ptr<ITfTextInputProcessor> service;
    ASSERT_EQ(factory->CreateInstance(
                  nullptr, IID_ITfTextInputProcessor, reinterpret_cast<void**>(service.put())),
              S_OK);
    ASSERT_NE(service.get(), nullptr);

    wil::com_ptr<ITfKeyEventSink> key_sink;
    EXPECT_EQ(
        service->QueryInterface(IID_ITfKeyEventSink, reinterpret_cast<void**>(key_sink.put())),
        S_OK);
    key_sink.reset();

    // legacy reference IME parity contract: the four V16-audit-gap interfaces must be

    // exposed by the text service.

    wil::com_ptr<ITfTextEditSink> text_edit_sink;
    EXPECT_EQ(service->QueryInterface(IID_ITfTextEditSink,
                                      reinterpret_cast<void**>(text_edit_sink.put())),
              S_OK);
    text_edit_sink.reset();
    wil::com_ptr<ITfThreadFocusSink> thread_focus_sink;
    EXPECT_EQ(service->QueryInterface(IID_ITfThreadFocusSink,
                                      reinterpret_cast<void**>(thread_focus_sink.put())),
              S_OK);
    thread_focus_sink.reset();
    wil::com_ptr<ITfDisplayAttributeProvider> display_attribute_provider;
    EXPECT_EQ(service->QueryInterface(IID_ITfDisplayAttributeProvider,
                                      reinterpret_cast<void**>(display_attribute_provider.put())),
              S_OK);
    // Exercise the real display-attribute provider outputs and BSTR lifetime.
    wil::com_ptr<IEnumTfDisplayAttributeInfo> attribute_enumerator;
    ASSERT_EQ(display_attribute_provider->EnumDisplayAttributeInfo(attribute_enumerator.put()),
              S_OK);
    ASSERT_NE(attribute_enumerator.get(), nullptr);

    wil::com_ptr<ITfDisplayAttributeInfo> enumerated_input;
    ULONG fetched = 0;
    ASSERT_EQ(attribute_enumerator->Next(1, enumerated_input.put(), &fetched), S_OK);
    ASSERT_EQ(fetched, 1U);
    ASSERT_NE(enumerated_input.get(), nullptr);

    wil::unique_bstr input_description;
    ASSERT_EQ(enumerated_input->GetDescription(input_description.put()), S_OK);
    ASSERT_NE(input_description.get(), nullptr);
    EXPECT_STREQ(input_description.get(), L"Suborno Text Service Display Attribute Input");

    wil::com_ptr<ITfDisplayAttributeInfo> enumerated_converted;
    fetched = 0;
    ASSERT_EQ(attribute_enumerator->Next(1, enumerated_converted.put(), &fetched), S_OK);
    ASSERT_EQ(fetched, 1U);
    ASSERT_NE(enumerated_converted.get(), nullptr);

    wil::unique_bstr converted_description;
    ASSERT_EQ(enumerated_converted->GetDescription(converted_description.put()), S_OK);
    ASSERT_NE(converted_description.get(), nullptr);
    EXPECT_STREQ(converted_description.get(), L"Suborno Text Service Display Attribute Converted");

    wil::com_ptr<ITfDisplayAttributeInfo> looked_up_input;
    ASSERT_EQ(display_attribute_provider->GetDisplayAttributeInfo(
                  suborno::platform::windows::GUID_DISPLAY_ATTRIBUTE_INPUT, looked_up_input.put()),
              S_OK);
    ASSERT_NE(looked_up_input.get(), nullptr);

    wil::com_ptr<ITfDisplayAttributeInfo> looked_up_converted;
    ASSERT_EQ(display_attribute_provider->GetDisplayAttributeInfo(
                  suborno::platform::windows::GUID_DISPLAY_ATTRIBUTE_CONVERTED,
                  looked_up_converted.put()),
              S_OK);
    ASSERT_NE(looked_up_converted.get(), nullptr);

    display_attribute_provider.reset();
    service.reset();
    factory.reset();

    // The enumerator and returned attribute objects own independent module
    // references; the DLL must remain loaded until every client reference is
    // released, even after the text service and class factory are gone.
    EXPECT_EQ(DllCanUnloadNow(), S_FALSE);

    looked_up_converted.reset();
    looked_up_input.reset();
    enumerated_converted.reset();
    enumerated_input.reset();
    attribute_enumerator.reset();
    EXPECT_EQ(DllCanUnloadNow(), S_OK);
}

TEST(WindowsTsfContractTest, RejectsUnknownClassesAndBalancesServerLocks) {
    int placeholder = 0;
    void* object = &placeholder;
    EXPECT_EQ(DllGetClassObject(GUID_NULL, IID_IClassFactory, &object), CLASS_E_CLASSNOTAVAILABLE);
    EXPECT_EQ(object, nullptr);

    wil::com_ptr<IClassFactory> factory;
    ASSERT_EQ(DllGetClassObject(suborno::platform::windows::CLSID_SubornoTextService,
                                IID_IClassFactory,
                                reinterpret_cast<void**>(factory.put())),
              S_OK);
    EXPECT_EQ(factory->LockServer(FALSE), E_UNEXPECTED);
}

TEST(WindowsTsfContractTest, KeepsOneSwitcherEntryAndMigratesLegacyLayoutProfiles) {
    if (!is_process_elevated()) {
        GTEST_SKIP() << "This test performs real Windows COM/TSF registration. "
                        "Run the test from an elevated terminal to exercise registration.";
    }

    ComApartment apartment;
    ASSERT_TRUE(apartment.initialized());
    const LANGID language_id =
        suborno::platform::windows::get_suborno_profile_language_id();
    ASSERT_NE(language_id, 0);
    EXPECT_EQ(language_id, ::GetUserDefaultUILanguage());

    // Start from a clean registration, then recreate the six-profile layout
    // shape shipped by the retired integration build. The production
    // unregistration path must remove every profile owned by this CLSID.
    EXPECT_EQ(DllUnregisterServer(), S_OK);
    ASSERT_EQ(DllRegisterServer(), S_OK);

    wil::com_ptr<ITfInputProcessorProfiles> profiles;
    ASSERT_EQ(::CoCreateInstance(CLSID_TF_InputProcessorProfiles,
                                 nullptr,
                                 CLSCTX_INPROC_SERVER,
                                 IID_PPV_ARGS(profiles.put())),
              S_OK);

    constexpr GUID legacy_layout_profile_ids[] = {
        {0x6a3019e1, 0xb48c, 0x4e3d, {0x8f, 0x72, 0x4b, 0x4b, 0x0a, 0x9d, 0x2f, 0x11}},
        {0x6a3019e1, 0xb48c, 0x4e3d, {0x8f, 0x72, 0x4b, 0x4b, 0x0a, 0x9d, 0x2f, 0x12}},
        {0x6a3019e1, 0xb48c, 0x4e3d, {0x8f, 0x72, 0x4b, 0x4b, 0x0a, 0x9d, 0x2f, 0x13}},
        {0x6a3019e1, 0xb48c, 0x4e3d, {0x8f, 0x72, 0x4b, 0x4b, 0x0a, 0x9d, 0x2f, 0x14}},
        {0x6a3019e1, 0xb48c, 0x4e3d, {0x8f, 0x72, 0x4b, 0x4b, 0x0a, 0x9d, 0x2f, 0x15}},
    };
    constexpr const wchar_t* legacy_layout_descriptions[] = {
        L"Suborno - Classic",
        L"Suborno - Smart",
        L"Suborno - Khipro",
        L"Suborno - Probhat",
        L"Suborno - National",
    };

    wchar_t module_path[32768]{};
    const HMODULE service_module = ::GetModuleHandleW(L"suborno_windows_tsf.dll");
    ASSERT_NE(service_module, nullptr);
    const DWORD module_path_length =
        ::GetModuleFileNameW(service_module, module_path, static_cast<DWORD>(_countof(module_path)));
    ASSERT_GT(module_path_length, 0U);
    ASSERT_LT(module_path_length, static_cast<DWORD>(_countof(module_path)));

    for (std::size_t index = 0;
         index < _countof(legacy_layout_profile_ids);
         ++index) {
        const std::wstring description(legacy_layout_descriptions[index]);
        EXPECT_EQ(profiles->AddLanguageProfile(
                      suborno::platform::windows::CLSID_SubornoTextService,
                      language_id,
                      legacy_layout_profile_ids[index],
                      description.c_str(),
                      static_cast<ULONG>(description.size()),
                      module_path,
                      module_path_length,
                      0),
                  S_OK) << "Unable to seed legacy profile " << index;
        EXPECT_EQ(profiles->EnableLanguageProfile(
                      suborno::platform::windows::CLSID_SubornoTextService,
                      language_id,
                      legacy_layout_profile_ids[index],
                      TRUE),
                  S_OK) << "Unable to enable legacy profile " << index;
    }

    // This is the exact upgrade/uninstall operation used by the installer.
    // It must clear the five legacy layout profiles and the old phonetic one.
    EXPECT_EQ(DllUnregisterServer(), S_OK);
    EXPECT_EQ(DllRegisterServer(), S_OK);

    wil::com_ptr<ITfInputProcessorProfiles> updated_profiles;
    const HRESULT updated_profiles_result =
        ::CoCreateInstance(CLSID_TF_InputProcessorProfiles,
                           nullptr,
                           CLSCTX_INPROC_SERVER,
                           IID_PPV_ARGS(updated_profiles.put()));
    EXPECT_EQ(updated_profiles_result, S_OK);

    if (SUCCEEDED(updated_profiles_result)) {
        wil::com_ptr<IEnumTfLanguageProfiles> language_profiles;
        const HRESULT enumeration_result =
            updated_profiles->EnumLanguageProfiles(language_id, language_profiles.put());
        EXPECT_EQ(enumeration_result, S_OK);

        if (SUCCEEDED(enumeration_result)) {
            std::size_t suborno_profile_count = 0;
            bool current_profile_found = false;
            for (;;) {
                TF_LANGUAGEPROFILE language_profile{};
                ULONG fetched = 0;
                const HRESULT next_result =
                    language_profiles->Next(1, &language_profile, &fetched);
                if (FAILED(next_result)) {
                    ADD_FAILURE() << "TSF language-profile enumeration failed: 0x"
                                  << std::hex << static_cast<unsigned long>(next_result);
                    break;
                }
                if (fetched == 0) {
                    break;
                }
                if (::IsEqualCLSID(language_profile.clsid,
                                   suborno::platform::windows::CLSID_SubornoTextService)) {
                    ++suborno_profile_count;
                    current_profile_found =
                        current_profile_found
                        || ::IsEqualGUID(
                            language_profile.guidProfile,
                            suborno::platform::windows::GUID_LANGUAGE_PROFILE_SUBORNO_BENGALI);
                    EXPECT_EQ(language_profile.langid, language_id);
                }
            }
            EXPECT_EQ(suborno_profile_count, 1U)
                << "The Windows input switcher must contain exactly one Suborno entry.";
            EXPECT_TRUE(current_profile_found)
                << "The sole Suborno entry must be the current single TSF profile.";
        }

        wil::unique_bstr description;
        const HRESULT description_result = updated_profiles->GetLanguageProfileDescription(
            suborno::platform::windows::CLSID_SubornoTextService,
            language_id,
            suborno::platform::windows::GUID_LANGUAGE_PROFILE_SUBORNO_BENGALI,
            description.put());
        EXPECT_EQ(description_result, S_OK);
        if (SUCCEEDED(description_result) && description.get() != nullptr) {
            EXPECT_STREQ(description.get(), L"Suborno (Bengali)");
            BOOL enabled = FALSE;
            EXPECT_EQ(updated_profiles->IsEnabledLanguageProfile(
                          suborno::platform::windows::CLSID_SubornoTextService,
                          language_id,
                          suborno::platform::windows::GUID_LANGUAGE_PROFILE_SUBORNO_BENGALI,
                          &enabled),
                      S_OK);
            EXPECT_NE(enabled, FALSE);
        } else {
            ADD_FAILURE() << "The registered language profile has no description.";
        }
    }

    EXPECT_EQ(DllUnregisterServer(), S_OK);
}

TEST(CandidateListUIElementTest, SupportsDefaultAndHostDefinedCandidatePages) {
    std::vector<suborno::layout::Candidate> candidates;
    for (std::size_t index = 0; index < 10; ++index) {
        candidates.push_back({
            .text = "candidate-" + std::to_string(index),
            .normalized_text = "candidate-" + std::to_string(index),
            .stable_id = "candidate:" + std::to_string(index),
        });
    }

    suborno::platform::windows::CandidateListUIElement::Options default_options;
    auto* element = new suborno::platform::windows::CandidateListUIElement(
        nullptr, candidates, 0, default_options, {}, {});

    UINT page_count = 0;
    EXPECT_EQ(element->GetPageIndex(nullptr, 0, &page_count), S_OK);
    EXPECT_EQ(page_count, 2U);

    // The default Options persist ui.candidate_fixed_height=on, so the

    // default page size is the fixed five-row window (fixed_candidates_per_page,

    // page starts {0, 5} for ten candidates). The earlier draft asserted 8U

    // here, contradicting the designed default; the real MSVC run of

    // 2026-11-25 caught the mismatch. The auto-height 8-per-page mode is

    // exercised separately below.

    UINT default_pages[2]{};
    EXPECT_EQ(element->GetPageIndex(default_pages, 2, &page_count), S_OK);
    EXPECT_EQ(default_pages[0], 0U);
    EXPECT_EQ(default_pages[1], 5U);

    EXPECT_EQ(element->SetSelection(9), S_OK);
    UINT current_page = 0;
    EXPECT_EQ(element->GetCurrentPage(&current_page), S_OK);
    EXPECT_EQ(current_page, 1U);

    UINT custom_pages[]{0, 3, 7};
    EXPECT_EQ(element->SetPageIndex(custom_pages, 3), S_OK);
    EXPECT_EQ(element->GetCurrentPage(&current_page), S_OK);
    EXPECT_EQ(current_page, 2U);

    UINT actual_custom_pages[3]{};
    EXPECT_EQ(element->GetPageIndex(actual_custom_pages, 3, &page_count), S_OK);
    EXPECT_EQ(actual_custom_pages[0], 0U);
    EXPECT_EQ(actual_custom_pages[1], 3U);
    EXPECT_EQ(actual_custom_pages[2], 7U);

    element->Release();

    // Auto-height mode (ui.candidate_fixed_height=off) pages eight candidates

    // at a time: page starts {0, 8} for the same ten candidates.

    auto auto_options = default_options;
    auto_options.fixed_height = false;
    auto* auto_element = new suborno::platform::windows::CandidateListUIElement(
        nullptr, candidates, 0, auto_options, {}, {});
    UINT auto_page_count = 0;
    EXPECT_EQ(auto_element->GetPageIndex(nullptr, 0, &auto_page_count), S_OK);
    EXPECT_EQ(auto_page_count, 2U);
    UINT auto_pages[2]{};
    EXPECT_EQ(auto_element->GetPageIndex(auto_pages, 2, &auto_page_count), S_OK);
    EXPECT_EQ(auto_pages[0], 0U);
    EXPECT_EQ(auto_pages[1], 8U);
    EXPECT_EQ(auto_element->SetSelection(9), S_OK);
    UINT auto_current_page = 0;
    EXPECT_EQ(auto_element->GetCurrentPage(&auto_current_page), S_OK);
    EXPECT_EQ(auto_current_page, 1U);
    auto_element->Release();
}

TEST(CandidateListUIElementTest, ExposesCandidateStringsAndSelectionThroughTsfContracts) {
    const std::vector<suborno::layout::Candidate> candidates{
        {.text = "আমি", .normalized_text = "ami", .stable_id = "candidate:ami"},
        {.text = "আমরা", .normalized_text = "amra", .stable_id = "candidate:amra"},
    };
    suborno::platform::windows::CandidateListUIElement::Options options;
    options.vertical_orientation = false;  // horizontal row layout

    auto* element = new suborno::platform::windows::CandidateListUIElement(
        nullptr, candidates, 1, options, {}, {});

    UINT count = 0;
    EXPECT_EQ(element->GetCount(&count), S_OK);
    EXPECT_EQ(count, 2U);

    UINT selection = 0;
    EXPECT_EQ(element->GetSelection(&selection), S_OK);
    EXPECT_EQ(selection, 1U);

    BSTR candidate = nullptr;
    EXPECT_EQ(element->GetString(0, &candidate), S_OK);
    ASSERT_NE(candidate, nullptr);
    EXPECT_EQ(std::wstring(candidate), L"আমি");
    ::SysFreeString(candidate);

    GUID element_guid{};
    EXPECT_EQ(element->GetGUID(&element_guid), S_OK);
    EXPECT_TRUE(::IsEqualGUID(element_guid,
                              suborno::platform::windows::suborno_candidate_list_uielement_guid));

    UINT page_count = 0;
    EXPECT_EQ(element->GetPageIndex(nullptr, 0, &page_count), S_OK);
    EXPECT_EQ(page_count, 1U);

    element->Release();
}
