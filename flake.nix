{
  description = "rust-aes-ctr bench/throughput tool with VAES-enabled dependencies";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        crossPkgs = import nixpkgs {
          inherit system;
          crossSystem = pkgs.lib.systems.examples.mingwW64;
        };

        commonAttrs = {
          pname = "rust-aes-ctr";
          version = "0.1.0";
          src = ./.;
          cargoLock = {
            lockFile = ./Cargo.lock;
            outputHashes = {
              "aes-0.9.0-rc.2" = "sha256-zHzDD72p/uqx0w3uaqQPpRD6g8yNFW5uQ7i2DYXRZss=";
            };
          };
          # Strip tests for speed; this crate is just a small tool.
          doCheck = false;
        };
      in
      rec {
        packages.default = pkgs.rustPlatform.buildRustPackage commonAttrs;

        # Cross build a mostly-static Windows .exe (AVX-aware; uses gnu toolchain).
        packages.windows-x86_64 = crossPkgs.rustPlatform.buildRustPackage (commonAttrs // {
          # Ensure we link the MinGW CRT statically to avoid extra DLL deps.
          RUSTFLAGS = "-C target-feature=+crt-static";
        });

        devShells.default = pkgs.mkShell {
          inputsFrom = [ packages.default ];
          nativeBuildInputs = [
            pkgs.rustc
            pkgs.cargo
            pkgs.clippy
            pkgs.rustfmt
            pkgs.pkg-config
          ];
        };
      });
}
