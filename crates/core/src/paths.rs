use std::path::PathBuf;

use crate::error::{Error, Result};

/// Location of all local data. Override with the `FOUR04ME_HOME` environment variable.
#[derive(Debug, Clone)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn resolve() -> Result<Self> {
        if let Ok(p) = std::env::var("FOUR04ME_HOME") {
            return Ok(Self::at(PathBuf::from(p)));
        }
        let dirs = directories::ProjectDirs::from("org", "404ME", "404ME")
            .ok_or_else(|| Error::Invalid("no home directory found".into()))?;
        Ok(Self::at(dirs.data_dir().to_path_buf()))
    }

    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn db(&self) -> PathBuf {
        self.root.join("404me.db")
    }
    pub fn evidence_dir(&self) -> PathBuf {
        self.root.join("evidence")
    }
    pub fn outbox_dir(&self) -> PathBuf {
        self.root.join("outbox")
    }
    pub fn export_dir(&self) -> PathBuf {
        self.root.join("exports")
    }
    pub fn catalog_cache(&self) -> PathBuf {
        self.root.join("catalog.json")
    }

    /// Public leak list from Have I Been Pwned (no personal data).
    pub fn breach_list(&self) -> PathBuf {
        self.root.join("breaches.json")
    }

    pub fn ensure(&self) -> Result<()> {
        for d in [
            self.root.clone(),
            self.evidence_dir(),
            self.outbox_dir(),
            self.export_dir(),
        ] {
            std::fs::create_dir_all(&d)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_lives_under_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths::at(dir.path().join("data"));
        assert_eq!(p.db(), p.root.join("404me.db"));
        assert_eq!(p.catalog_cache(), p.root.join("catalog.json"));
        p.ensure().unwrap();
        for d in [&p.root, &p.evidence_dir(), &p.outbox_dir(), &p.export_dir()] {
            assert!(d.is_dir(), "{d:?}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(std::fs::metadata(d).unwrap().permissions().mode() & 0o777, 0o700);
            }
        }
        // Idempotent.
        p.ensure().unwrap();
    }

    /// Without `FOUR04ME_HOME` (no test of this binary sets it) the platform's data
    /// folder is used. Only the path is computed; nothing is created there.
    /// `FOUR04ME_HOME` itself is covered by `tests/engine_paths.rs`.
    #[test]
    fn default_location_is_the_platform_data_folder() {
        if std::env::var_os("FOUR04ME_HOME").is_some() {
            return; // set in the developer's shell: nothing to check here
        }
        let p = Paths::resolve().unwrap();
        assert!(p.root.is_absolute(), "{:?}", p.root);
        assert!(
            p.root.to_string_lossy().to_lowercase().contains("404me"),
            "{:?}",
            p.root
        );
    }
}
