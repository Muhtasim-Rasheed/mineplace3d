use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["build-mods"] => build_mods(),
        ["test"] => {
            build_mods()?;
            let status = Command::new(cargo()).args(["test"]).status()?;
            anyhow::ensure!(status.success(), "compilation failed or some tests failed");
            Ok(())
        }
        ["run", "client"] => {
            build_mods()?;
            let status = Command::new(cargo())
                .args(["run", "-p", "mp3d-client"])
                .status()?;
            anyhow::ensure!(status.success(), "compilation failed or client crashed");
            Ok(())
        }
        ["run", "server"] => {
            build_mods()?;
            let status = Command::new(cargo())
                .args(["run", "-p", "mp3d-server"])
                .status()?;
            anyhow::ensure!(status.success(), "compilation failed or server crashed");
            Ok(())
        }
        _ => anyhow::bail!("usage: cargo xtask <build-mods|test|run <client|server>>"),
    }
}

struct ModCrate {
    package: String,
    lib_name: String,
    dir: PathBuf,
}

fn build_mods() -> Result<()> {
    let meta = cargo_metadata::MetadataCommand::new().no_deps().exec()?;
    let target_dir = meta.target_directory.clone().into_std_path_buf();
    let out = meta.workspace_root.join("dist/mods").into_std_path_buf();
    let mods = find_mods(&meta);

    for mod_crate in mods {
        build_mod(&mod_crate, &out, &target_dir)?;
    }

    Ok(())
}

fn find_mods(meta: &cargo_metadata::Metadata) -> Vec<ModCrate> {
    let mods_root = meta.workspace_root.join("mods");

    meta.workspace_packages()
        .into_iter()
        .filter(|p| {
            p.manifest_path.starts_with(&mods_root)
                && p.targets.iter().any(|t| {
                    t.crate_types
                        .iter()
                        .any(|c| *c == cargo_metadata::CrateType::CDyLib)
                })
        })
        .map(|p| {
            let package = p.name.to_string();
            let lib_name = package.replace("-", "_");
            ModCrate {
                package,
                lib_name,
                dir: p
                    .manifest_path
                    .parent()
                    .unwrap()
                    .to_path_buf()
                    .into_std_path_buf(),
            }
        })
        .collect()
}

fn build_mod(mod_crate: &ModCrate, out: &Path, target_dir: &Path) -> Result<()> {
    let manifest_path = mod_crate.dir.join("Cargo.toml");

    let status = Command::new(cargo())
        .args([
            "build",
            "--release",
            "--target",
            "wasm32-wasip2",
            "--manifest-path",
        ])
        .arg(manifest_path)
        .status()?;

    anyhow::ensure!(status.success(), "couldn't build mod {}", mod_crate.package);

    let name = mod_crate.dir.file_name().unwrap();
    let dest = out.join(name);
    std::fs::create_dir_all(&dest)?;
    std::fs::copy(mod_crate.dir.join("mod.toml"), dest.join("mod.toml"))?;
    copy(&mod_crate.dir.join("data"), &dest.join("data"))?;

    let wasm = target_dir.join(format!("wasm32-wasip2/release/{}.wasm", mod_crate.lib_name));
    std::fs::copy(wasm, dest.join("mod.wasm"))?;
    Ok(())
}

fn copy(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(&dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), &dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or("cargo".into())
}
