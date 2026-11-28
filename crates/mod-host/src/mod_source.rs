use std::path::{Path, PathBuf};

use anyhow::Context;

const BASE_MOD: include_dir::Dir = include_dir::include_dir!("dist/mods/base");

/// A place from which the mod host can load a mod from
pub enum ModSource {
    /// The embedded mod source reads the base mod's files that has been bundled with the program.
    Embedded,

    /// The directory mod source reads the mod's files from the given directory
    Dir(PathBuf),
}

impl ModSource {
    /// Read a file for this source.
    pub fn read(&self, file: impl AsRef<Path>) -> anyhow::Result<Vec<u8>> {
        match self {
            Self::Embedded => BASE_MOD
                .get_file(file.as_ref())
                .map(|v| v.contents().to_vec())
                .with_context(|| {
                    format!("base mod file {} does not exist", file.as_ref().display())
                }),
            Self::Dir(path) => Ok(std::fs::read(path.join(file))?),
        }
    }

    /// List entries in a directory in this source.
    pub fn list(&self, dir: impl AsRef<Path>) -> anyhow::Result<Vec<PathBuf>> {
        match self {
            Self::Embedded => BASE_MOD
                .get_dir(dir.as_ref())
                .map(|v| v.entries().iter().map(|e| e.path().to_path_buf()).collect())
                .with_context(|| {
                    format!(
                        "base mod directory {} does not exist",
                        dir.as_ref().display()
                    )
                }),
            Self::Dir(path) => {
                let entries = std::fs::read_dir(path.join(dir))?;
                let paths = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
                Ok(paths)
            }
        }
    }
}
