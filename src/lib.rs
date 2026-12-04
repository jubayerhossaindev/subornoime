#![allow(non_snake_case)]
#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(windows)]
pub mod tsf;

#[cfg(windows)]
pub mod phonetic;

#[cfg(windows)]
pub mod session;

#[cfg(windows)]
pub mod settings;

#[cfg(windows)]
pub use tsf::verify_registered_service;

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_tsf_identity_is_preserved() {
        assert_eq!(crate::tsf::CLSID_SUBORNO_TEXT_SERVICE.data1, 0xE1CC38E7);
        assert_eq!(crate::tsf::GUID_SUBORNO_BENGALI_PROFILE.data1, 0x4B3E70D4);
        assert_eq!(crate::tsf::LANGUAGE_ID_BENGALI_BANGLADESH, 0x0845);
    }
}
