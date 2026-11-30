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
