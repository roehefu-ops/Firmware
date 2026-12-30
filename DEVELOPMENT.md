# Firmware development environment

This repository provides a Nix flake dev shell for the ESP32-S3 firmware.
It supports local NixOS/Linux development and GitHub Codespaces.

## Local requirements

- Nix with flakes enabled
- direnv
- nix-direnv

The flake contains the development tools, including `direnv` and
`nix-direnv`, but direnv must be installed and hooked into the interactive
shell before it can activate the flake.

On NixOS, enable the integration in your system or Home Manager configuration:

```nix
programs.direnv = {
  enable = true;
  nix-direnv.enable = true;
};
```

For other Linux distributions, install direnv and nix-direnv using the
distribution's package manager or Nix profile, then enable the hook for your
shell.

From the repository root, approve the project environment once:

```sh
direnv allow
```

The root `.envrc` runs `use flake`, so entering the repository activates
the default development shell automatically.

## GitHub Codespaces

The `.devcontainer/devcontainer.json` uses the official Nix Dev Container
Feature. It installs:

- Nix with `nix-command` and `flakes` enabled
- direnv
- nix-direnv

During Codespace creation, `postCreateCommand` configures the nix-direnv
startup file, enables the Bash direnv hook, approves the repository's
`.envrc`, and evaluates the development shell once. The VS Code direnv
extension is also installed.

After the Codespace is created, open a new terminal. The development
environment should activate automatically in the repository. Check it with:

```sh
direnv status
```

## ESP toolchain bootstrap

The flake's shell uses Cargo Binstall to install/update these ESP tools:

- `espflash`
- `esp-generate`
- `espup`

If `~/export-esp.sh` does not exist, the shell runs `espup install`.
It then sources that file to load the Espressif Xtensa toolchain.

The ESP tools are managed by Cargo, matching the setup in my-NixOS. The
Xtensa toolchain is installed per user by `espup`, not copied into this
repository or the Nix store.

## Build and flash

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

The current flake target is `x86_64-linux`. Do not commit
`export-esp.sh`, Rust toolchains, build output, or local device
configuration.
