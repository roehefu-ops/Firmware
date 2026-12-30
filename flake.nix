{
  description = "Firmware development environment (ESP32-S3 / ESP-HAL)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; };
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustup
              cargo
              rustc
              cargo-binstall
              espup
              espflash
              esp-generate
              probe-rs-tools
              pkg-config
              openssl
              clang
              llvmPackages.libclang
              cmake
              ninja
              dfu-util
              minicom
              picocom
              git
            ];

            shellHook = ''
              # espup installs Espressif's Xtensa toolchain outside the Nix store.
              if [ -f "$HOME/export-esp.sh" ]; then
                source "$HOME/export-esp.sh"
                echo "ESP Rust toolchain loaded from ~/export-esp.sh"
              else
                echo "ESP toolchain is not installed yet."
                echo "Run: espup install"
                echo "Then re-enter this shell; ~/export-esp.sh will be loaded automatically."
              fi

              echo "Firmware dev shell ready (ESP32-S3 / ESP-HAL)"
            '';
          };
        });
    };
}
