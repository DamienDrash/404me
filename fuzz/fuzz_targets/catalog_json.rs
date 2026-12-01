//! The online catalog (catalog.json). The signature is checked before parsing in the app, but the
//! parser and validator must not panic on any input either.
#![no_main]
use four04me_core::catalog::Catalog;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else { return };
    if let Ok(c) = Catalog::from_json(s) {
        let _ = c.validate();
        let _ = c.to_json();
    }
});
