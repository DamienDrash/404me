//! The provider's Authentication-Results header and the From line, which decide whether a reply
//! is marked as coming from the broker (security reviews R19 and A9).
#![no_main]
use four04me_core::{catalog, mail};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else { return };
    let auth = mail::SenderAuth::parse(s);
    let _ = auth.is_empty();
    if let Some(addr) = mail::address_of(s) {
        // A parsed address always has a domain the checks can compare.
        let domain = addr.rsplit('@').next().unwrap_or_default();
        let _ = catalog::base_domain(domain);
    }
    let _ = catalog::base_domain(s);
});
