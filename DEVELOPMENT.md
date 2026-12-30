# Firmware development environment

This repository provides a Nix flake dev shell for the ESP32-S3 firmware.
It is intended for contributors using Nix with direnv (including NixOS).

## Requirements

- Nix with flakes enabled
- direnv
- nix-direnv (recommended, enables efficient flake environment reloads)

Install or enable direnv and nix-direnv using your operating system's package
manager. On NixOS, you can enable them in your system or Home Manager
configuration.

## First-time setup

From the repository root:

```sh
direnv allow
```

The `.envrc` loads the default flake dev shell. On the first entry, install
Espressif's Xtensa Rust toolchain:

```sh
espup install
```

Then leave and re-enter the repository (or reload direnv). The shell loads
`~/export-esp.sh` automatically when it exists.

## Useful commands

Run Cargo commands from the repository root, or change into `main-board/`:

```sh
cd main-board
cargo check
cargo build --release
```

The board's Cargo configuration selects
`xtensa-esp32s3-none-elf` and configures `espflash` as its runner. Connect
the ESP32-S3 board and use the configured runner with:

```sh
cargo run
```

The shell currently targets `x86_64-linux`. The Espressif toolchain is
installed per user by `espup`, not copied into this repository or the Nix
store. Do not commit `export-esp.sh`, Rust toolchains, build output, or local
device configuration.
