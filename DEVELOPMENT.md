# Firmware development environment

This repository provides a Nix flake dev shell for the ESP32-S3 firmware.
It is intended for contributors using Nix with direnv (including NixOS) and
GitHub Codespaces.

## Requirements

- Nix with flakes enabled
- direnv
- nix-direnv (recommended, enables efficient flake environment reloads)

On NixOS, enable Nix flakes, direnv, and nix-direnv in your system or
Home Manager configuration.

GitHub Codespaces uses the repository's `.devcontainer/devcontainer.json`.
It installs Nix and enables the `nix-command` and `flakes` experimental
features. The initial Codespace setup evaluates the development shell once;
run `nix develop` in a terminal to enter it.

## First-time setup (local)

From the repository root:

```sh
direnv allow
```

The `.envrc` loads the default flake dev shell. On first entry, the shell
uses Cargo Binstall to install the ESP CLI tools:

- `espflash`
- `esp-generate`
- `espup`

The tools are managed by Cargo, not Nix, matching the setup in my-NixOS.
The shell then runs `espup install` when `~/export-esp.sh` does not exist,
and sources that file automatically on entry.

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
