# Firmware

ESP32-S3 firmware project using Rust and [ESP-HAL](https://github.com/esp-rs/esp-hal).

## Development environment

A Nix flake and direnv configuration provides the development environment.
GitHub Codespaces installs Nix, direnv, and nix-direnv automatically.
See [DEVELOPMENT.md](./DEVELOPMENT.md) for setup instructions.

For local development, install Nix with Flakes, direnv, and nix-direnv, then
run `direnv allow` from the repository root. In Codespaces, the Dev Container
configures direnv automatically.

The dev shell installs `espflash`, `esp-generate`, and `espup` through
Cargo Binstall and bootstraps the Xtensa toolchain with `espup install`
when needed.
