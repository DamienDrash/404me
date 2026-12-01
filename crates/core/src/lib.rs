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
pub mod leak_services;
pub mod leaks;
pub mod mail;
pub mod model;
pub mod paths;
pub mod search;
pub mod secrets;
pub mod store;
pub mod templates;
pub mod version;

pub use engine::Engine;

#[cfg(test)]
mod e2e_tests;
pub use error::{Error, Msg, Result};
