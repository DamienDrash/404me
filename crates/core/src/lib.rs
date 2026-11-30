//! 404ME – Person not found.
//!
//! Core library: catalog, templates, encrypted local store, mail, deadlines and
//! the rules derived from EU/German law (see `docs/legal/`).

pub mod catalog;
pub mod classify;
pub mod dashboard;
pub mod dossier;
pub mod engine;
pub mod error;
pub mod i18n;
pub mod mail;
pub mod model;
pub mod paths;
pub mod search;
pub mod secrets;
pub mod store;
pub mod templates;
pub mod version;

pub use engine::Engine;
pub use error::{Error, Msg, Result};
