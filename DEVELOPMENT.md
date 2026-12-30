# Firmware development environment

This repository provides a Nix flake dev shell for the ESP32-S3 firmware.
It is intended for contributors using Nix with direnv (including NixOS) and
GitHub Codespaces.

## Requirements

- Nix with flakes enabled
- direnv and nix-direnv available in the login shell

The flake also includes direnv, nix-direnv, and nix in the development
shell, but these cannot bootstrap automatic activation: direnv must already be
installed and its shell hook enabled before entering the flake.

On NixOS, enable the integration in the system or Home Manager configuration:

```nix
programs.direnv = {
  enable = true;
  nix-direnv.enable = true;
};
```

For Nushell, configure the direnv hook according to the direnv Nushell integration
and ensure `direnv export nu` runs before each prompt.

## GitHub Codespaces

The repository `.devcontainer/devcontainer.json` installs Nix and enables
the `nix-command` and `flakes` experimental features. In the Codespace
terminal, install direnv and nix-direnv if they are not already available,
enable the hook for your shell, then run:

```sh
direnv allow
```

## First-time setup (local)

From the repository root:

```sh
direnv allow
```

The `.envrc` loads the default flake dev shell. On first entry, the shell
uses Cargo Binstall to install `espflash`, `esp-generate`, and `espup`.
The tools are managed by Cargo, matching the setup in my-NixOS.
The shell then runs `espup install` when `~/export-esp.sh` does not exist,
and sources that file automatically on entry.

## Useful commands

Run Cargo commands from the repository root, or change into `main-board/`:

```sh
cd main-board
cargo check
cargo build --release
```

The board Cargo configuration selects `xtensa-esp32s3-none-elf` and
configures `espflash` as its runner. Connect the ESP32-S3 board and use:

```sh
cargo run
```

The shell currently targets `x86_64-linux`. The Espressif toolchain is
installed per user by `espup`, not copied into this repository or the Nix
store. Do not commit `export-esp.sh`, Rust toolchains, build output, or local
device configuration.