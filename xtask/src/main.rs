use std::process::Command;

use anyhow::Result;

mod mods;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["build-mods"] => mods::build_all(),
        ["test"] => with_mods(&["test"]),
        ["run", pkg @ ("client" | "server")] => with_mods(&["run", "-p", &format!("mp3d-{pkg}")]),
        _ => anyhow::bail!("usage: cargo xtask <build-mods|test|run <client|server>>"),
    }
}

fn with_mods(args: &[&str]) -> Result<()> {
    mods::build_all()?;
    cargo(args)
}

fn cargo(args: &[&str]) -> Result<()> {
    let status = Command::new(cargo_bin()).args(args).status()?;
    anyhow::ensure!(status.success(), "`cargo {}` failed", args.join(" "));
    Ok(())
}

pub fn cargo_bin() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())
}
