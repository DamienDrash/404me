//! A broker's reply as raw RFC 5322 bytes: parsing, then everything the engine does with it
//! before a person reads it (classification, HTML to text, one-line summaries).
#![no_main]
use four04me_core::{classify, mail};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(m) = mail::parse_incoming(1, data) {
        let _ = classify::classify(&m.subject, &m.text);
        let _ = mail::address_of(&m.from);
        let _ = mail::one_line(&m.subject);
        let _ = m.auth.is_empty();
    }
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = mail::strip_html(s);
    }
});
