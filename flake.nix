{
  description = "Firmware development environment (ESP32-S3 / ESP-HAL)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { nixpkgs, ... }:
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

            LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";

            shellHook = ''
              export PATH="$HOME/.cargo/bin:$PATH"

              # Keep ESP CLI tools managed by Cargo, matching the my-NixOS setup.
              cargo binstall --no-confirm --locked espflash esp-generate espup

              # espup installs the Xtensa toolchain into the user's Rust directory.
              if [ ! -f "$HOME/export-esp.sh" ]; then
                espup install
              fi

              if [ -f "$HOME/export-esp.sh" ]; then
                source "$HOME/export-esp.sh"
              fi

              echo "Firmware dev shell ready (ESP32-S3 / ESP-HAL)"
            '';
          };
        });
    };
}
