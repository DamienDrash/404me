//! Secrets live in the OS keychain (macOS Keychain, Windows Credential Manager,
//! Secret Service on Linux) — never in files. Headless systems can use
//! `FOUR04ME_DB_KEY` (64 hex chars) instead.

use crate::error::{Error, Result};

const SERVICE: &str = "404ME";

fn entry(name: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, name).map_err(|e| Error::Secret(e.to_string().into()))
}

pub fn get(name: &str) -> Result<Option<String>> {
    match entry(name)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Error::Secret(e.to_string().into())),
    }
}

pub fn set(name: &str, value: &str) -> Result<()> {
    entry(name)?
        .set_password(value)
        .map_err(|e| Error::Secret(e.to_string().into()))
}

pub fn delete(name: &str) -> Result<()> {
    match entry(name)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Error::Secret(e.to_string().into())),
    }
}

/// Database key: env override, else keychain; created on first use.
pub fn database_key(create: bool) -> Result<[u8; 32]> {
    if let Ok(hexkey) = std::env::var("FOUR04ME_DB_KEY") {
        return parse_key(&hexkey);
    }
    if let Some(k) = get("database-key")? {
        return parse_key(&k);
    }
    if !create {
        return Err(Error::Secret("no database key found – run `404me init` first".into()));
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|e| Error::Secret(e.to_string().into()))?;
    set("database-key", &hex::encode(key))?;
    Ok(key)
}

fn parse_key(s: &str) -> Result<[u8; 32]> {
    let v = hex::decode(s.trim()).map_err(|_| Error::Secret("database key must be hex".into()))?;
    v.try_into()
        .map_err(|_| Error::Secret("database key must be 32 bytes".into()))
}

pub fn smtp_password_name(username: &str) -> String {
    format!("smtp:{username}")
}
pub fn imap_password_name(username: &str) -> String {
    format!("imap:{username}")
}

// The keychain itself is never touched in tests; `database_key` with
// `FOUR04ME_DB_KEY` is covered by `tests/engine_paths.rs`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_keys_are_32_hex_bytes() {
        let hex64 = "00112233445566778899aabbccddeeff00112233445566778899AABBCCDDEEFF";
        let k = parse_key(&format!("  {hex64}\n")).unwrap();
        assert_eq!(k[0], 0x00);
        assert_eq!(k[15], 0xff);
        assert_eq!(k[31], 0xff);
        let err = parse_key("zz").unwrap_err();
        assert_eq!(
            (err.kind(), err.detail().as_str()),
            ("secret", "database key must be hex")
        );
        let err = parse_key("0011").unwrap_err();
        assert_eq!(err.detail(), "database key must be 32 bytes");
    }

    #[test]
    fn password_entries_are_per_protocol() {
        assert_eq!(smtp_password_name("erika@example.org"), "smtp:erika@example.org");
        assert_eq!(imap_password_name("erika@example.org"), "imap:erika@example.org");
    }
}
