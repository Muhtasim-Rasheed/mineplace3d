use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};
use cargo_metadata::{CrateType, Metadata, MetadataCommand, Package};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct MetaSection {
    id: Option<String>,
    #[serde(default)]
    dependencies: HashMap<String, String>,
}

#[derive(Serialize)]
struct Manifest {
    name: String,
    version: String,
    dependencies: HashMap<String, String>,
}

struct ModCrate {
    package: String,
    lib_name: String,
    dir: PathBuf,
    manifest: Manifest,
}

pub fn build_all() -> Result<()> {
    let meta = MetadataCommand::new().no_deps().exec()?;
    let mods = discover(&meta)?;

    compile(&mods)?;

    let wasm_dir = meta
        .target_directory
        .join("wasm32-wasip2/release")
        .into_std_path_buf();
    let out = meta.workspace_root.join("dist/mods").into_std_path_buf();
    let _ = fs::remove_dir_all(&out);
    for m in &mods {
        package(m, &wasm_dir, &out).with_context(|| format!("packaging {}", m.package))?;
    }
    Ok(())
}

fn discover(meta: &Metadata) -> Result<Vec<ModCrate>> {
    let mods_root = meta.workspace_root.join("mods");
    meta.workspace_packages()
        .into_iter()
        .filter(|p| p.manifest_path.starts_with(&mods_root))
        .filter_map(|p| {
            let lib = p
                .targets
                .iter()
                .find(|t| t.crate_types.contains(&CrateType::CDyLib))?;
            Some(mod_crate(p, lib.name.replace('-', "_")))
        })
        .collect()
}

fn mod_crate(p: &Package, lib_name: String) -> Result<ModCrate> {
    let section: MetaSection = serde_json::from_value(p.metadata["mp3d"].clone())
        .with_context(|| format!("{}: bad or missing [package.metadata.mp3d]", p.name))?;
    Ok(ModCrate {
        package: p.name.to_string(),
        lib_name,
        dir: p
            .manifest_path
            .parent()
            .unwrap()
            .as_std_path()
            .to_path_buf(),
        manifest: Manifest {
            name: section.id.unwrap_or_else(|| p.name.to_string()),
            version: p.version.to_string(),
            dependencies: section.dependencies,
        },
    })
}

/// One cargo invocation for all mods so cargo can parallelize.
fn compile(mods: &[ModCrate]) -> Result<()> {
    if mods.is_empty() {
        return Ok(());
    }
    let mut cmd = Command::new(crate::cargo_bin());
    cmd.args(["build", "--release", "--target", "wasm32-wasip2"]);
    for m in mods {
        cmd.args(["-p", &m.package]);
    }
    anyhow::ensure!(cmd.status()?.success(), "mod compilation failed");
    Ok(())
}

fn package(m: &ModCrate, wasm_dir: &Path, out: &Path) -> Result<()> {
    let dest = out.join(&m.manifest.name);
    fs::create_dir_all(&dest)?;

    fs::write(dest.join("mod.toml"), toml::to_string_pretty(&m.manifest)?)?;

    let data = m.dir.join("data");
    if data.exists() {
        copy_dir(&data, &dest.join("data"))?;
    }

    fs::copy(
        wasm_dir.join(format!("{}.wasm", m.lib_name)),
        dest.join("mod.wasm"),
    )?;
    Ok(())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}
