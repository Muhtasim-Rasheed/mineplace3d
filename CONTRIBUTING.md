# Contributing to Mineplace3D

Thanks for wanting to contribute to Mineplace3D! To get help, consider joining our [Discord server](https://discord.gg/MB3BH499hk).

## Using the `cargo xtask` command

The `cargo test` and `cargo run` commands are not going to work well, because Mineplace3D gamma has the base mod that needs to be build before the game, and since managing that by hand is very tedious the project has a cargo alias that lets you test and run the project easily.

```sh
cargo xtask build-mods # build all mods in `/mods`
cargo xtask test # build all mods in `/mods` and run all tests
```

The client and server are not created yet, only the core of Mineplace3D so `cargo xtask run` will always return an error right now

## What each crate is for

- `crates/common` - Common things such as identifiers
- `crates/mod-host` - Loads and manages mods
- `crates/shared` - Used both by the client and the server
- `crates/world` - Manages blocks, chunks, worlds, etc.
- `mods/base` - Contains all the vanilla blocks, items and all that stuff
- `sdk/mp3d-mod-sdk` - SDK for building Mineplace3D mods
- `xtask` - The `cargo xtask` command
