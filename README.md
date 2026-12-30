# Firmware

ESP32-S3 firmware project using Rust and [ESP-HAL](https://github.com/esp-rs/esp-hal).

## Development environment

A Nix flake and direnv configuration is provided for a reproducible development
shell. GitHub Codespaces installs Nix, direnv, and nix-direnv automatically.
See [DEVELOPMENT.md](./DEVELOPMENT.md) for setup instructions.

Quick start (local, with Nix flakes, direnv, and nix-direnv installed):

```sh
direnv allow
```

The dev shell installs `espflash`, `esp-generate`, and `espup` through
Cargo Binstall, then runs `espup install` when the Espressif toolchain has
not yet been initialized.
