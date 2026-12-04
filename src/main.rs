#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
pub mod tsf;

#[cfg(windows)]
pub use tsf::verify_registered_service;

#[cfg(test)]
mod tests {
    #[test]
    fn language_profile_identity_is_stable() {
        assert_eq!(
            crate::tsf::LANGUAGE_ID_BENGALI_BANGLADESH,
            0x0845
        );
    }

    #[test]
    fn service_identity_matches_legacy_suborno_tsf() {
        assert_eq!(
            crate::tsf::CLSID_SUBORNO_TEXT_SERVICE.data1,
            0xE1CC38E7
        );
        assert_eq!(
            crate::tsf::GUID_SUBORNO_BENGALI_PROFILE.data1,
            0x4B3E70D4
        );
    }
}
