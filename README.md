# Firmware

ESP32-S3 firmware project using Rust and [ESP-HAL](https://github.com/esp-rs/esp-hal).

## Development environment

A Nix flake and direnv configuration is provided for a reproducible development
shell. See [DEVELOPMENT.md](./DEVELOPMENT.md) for prerequisites and first-time
ESP toolchain setup.

Quick start (with Nix flakes, direnv, and nix-direnv installed):

```sh
direnv allow
espup install
```

After `espup install`, re-enter the repository to load the Espressif toolchain.
