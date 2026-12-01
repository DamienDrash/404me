use std::fmt;

use thiserror::Error;

/// A message with a stable code for translation (M2.4).
///
/// `text` is the English wording the CLI prints. `code` is a stable identifier
/// the app translates (it matches the key `errors.<code>` in the app's locale
/// files); `args` fill the placeholders `{a}`, `{b}`, `{c}` in that order.
/// Messages without a specific code have an empty `code` and are shown with
/// the translated prefix of their error kind instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Msg {
    pub code: &'static str,
    pub args: Vec<String>,
    pub text: String,
}

impl Msg {
    /// A coded message; `args` are the values for `{a}`, `{b}`, `{c}`.
    pub fn new<I, S>(code: &'static str, args: I, text: impl Into<String>) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Msg {
            code,
            args: args.into_iter().map(Into::into).collect(),
            text: text.into(),
        }
    }

    /// A coded message without arguments.
    pub fn code(code: &'static str, text: impl Into<String>) -> Self {
        Msg::new(code, std::iter::empty::<String>(), text)
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl From<String> for Msg {
    fn from(text: String) -> Self {
        Msg {
            code: "",
            args: Vec::new(),
            text,
        }
    }
}

impl From<&str> for Msg {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}

/// All errors produced by the 404ME core.
#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("YAML error in {file}: {source}")]
    Yaml {
        file: String,
        #[source]
        source: serde_yaml::Error,
    },
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("template error: {0}")]
    Template(#[from] minijinja::Error),
    #[error("mail error: {0}")]
    Mail(Msg),
    #[error("network error: {0}")]
    Net(String),
    #[error("catalog invalid:\n{0}")]
    CatalogInvalid(String),
    #[error("signature check failed: {0}")]
    Signature(Msg),
    #[error("secret store error: {0}")]
    Secret(Msg),
    #[error("not found: {0}")]
    NotFound(Msg),
    /// A rule derived from the legal framework blocks this action (see docs/recht).
    #[error("not allowed: {0}")]
    Policy(Msg),
    #[error("invalid input: {0}")]
    Invalid(Msg),
}

impl Error {
    /// The kind of error as a stable code (`policy`, `invalid`, `mail`, …).
    pub fn kind(&self) -> &'static str {
        match self {
            Error::Io(_) => "io",
            Error::Db(_) => "database",
            Error::Yaml { .. } | Error::Json(_) | Error::CatalogInvalid(_) => "data",
            Error::Template(_) => "template",
            Error::Mail(_) => "mail",
            Error::Net(_) => "network",
            Error::Signature(_) => "signature",
            Error::Secret(_) => "secret",
            Error::NotFound(_) => "notFound",
            Error::Policy(_) => "notAllowed",
            Error::Invalid(_) => "invalid",
        }
    }

    /// The coded message, if this error carries one.
    pub fn msg(&self) -> Option<&Msg> {
        match self {
            Error::Mail(m)
            | Error::Signature(m)
            | Error::Secret(m)
            | Error::NotFound(m)
            | Error::Policy(m)
            | Error::Invalid(m) => Some(m),
            _ => None,
        }
    }

    /// The specific message code, or `None` if only the kind is known.
    pub fn code(&self) -> Option<&'static str> {
        self.msg().map(|m| m.code).filter(|c| !c.is_empty())
    }

    /// The arguments of the coded message (empty if there are none).
    pub fn args(&self) -> &[String] {
        self.msg().map(|m| m.args.as_slice()).unwrap_or(&[])
    }

    /// The message without the kind prefix (what the app shows after its own prefix).
    pub fn detail(&self) -> String {
        match self.msg() {
            Some(m) => m.text.clone(),
            None => match self {
                Error::Io(e) => e.to_string(),
                Error::Db(e) => e.to_string(),
                Error::Json(e) => e.to_string(),
                Error::Template(e) => e.to_string(),
                Error::Net(s) | Error::CatalogInvalid(s) => s.clone(),
                other => other.to_string(),
            },
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_keeps_the_english_text() {
        let e = Error::Policy(Msg::new(
            "alreadySent",
            ["404ME-AB12CD"],
            "404ME-AB12CD was already sent",
        ));
        assert_eq!(e.to_string(), "not allowed: 404ME-AB12CD was already sent");
        assert_eq!(e.code(), Some("alreadySent"));
        assert_eq!(e.args(), ["404ME-AB12CD".to_string()]);
        assert_eq!(e.kind(), "notAllowed");
        assert_eq!(e.detail(), "404ME-AB12CD was already sent");
    }

    #[test]
    fn uncoded_messages_have_only_a_kind() {
        let e = Error::Invalid("something odd".into());
        assert_eq!(e.code(), None);
        assert!(e.args().is_empty());
        assert_eq!(e.kind(), "invalid");
    }

    #[test]
    fn every_kind_has_a_stable_code_and_a_detail() {
        let yaml = serde_yaml::from_str::<u32>("[").unwrap_err();
        let json = serde_json::from_str::<u32>("x").unwrap_err();
        let cases: Vec<(Error, &str, &str)> = vec![
            (std::io::Error::other("disk full").into(), "io", "disk full"),
            (
                rusqlite::Error::InvalidColumnName("c".into()).into(),
                "database",
                "Invalid column name: c",
            ),
            (Error::CatalogInvalid("bad id".into()), "data", "bad id"),
            (Error::Net("timeout".into()), "network", "timeout"),
            (Error::Mail("refused".into()), "mail", "refused"),
            (Error::Signature("forged".into()), "signature", "forged"),
            (Error::Secret("locked".into()), "secret", "locked"),
            (Error::NotFound("broker x".into()), "notFound", "broker x"),
        ];
        for (e, kind, detail) in cases {
            assert_eq!(e.kind(), kind, "{e}");
            assert_eq!(e.detail(), detail, "{e:?}");
            assert_eq!(e.code(), None);
        }
        let e = Error::Json(json);
        assert_eq!(e.kind(), "data");
        assert!(e.msg().is_none() && e.args().is_empty());
        assert!(e.to_string().starts_with("JSON error: ") && e.to_string().ends_with(&e.detail()));
        let e = Error::Yaml {
            file: "brokers/x.yaml".into(),
            source: yaml,
        };
        assert_eq!(e.kind(), "data");
        assert!(
            e.detail().starts_with("YAML error in brokers/x.yaml: "),
            "{}",
            e.detail()
        );
        let e: Error = minijinja::Error::new(minijinja::ErrorKind::UndefinedError, "missing").into();
        assert_eq!(e.kind(), "template");
        assert!(e.detail().contains("missing"), "{}", e.detail());
    }

    #[test]
    fn messages_convert_from_text() {
        let m: Msg = "plain".into();
        assert_eq!((m.code, m.args.len(), m.to_string()), ("", 0, "plain".to_string()));
        let m = Msg::code("noMailAccount", "text");
        assert_eq!((m.code, m.text.as_str()), ("noMailAccount", "text"));
    }
}
