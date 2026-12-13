{
  description = "Hora, small utility for tracking your activity";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";

      pkgs = import nixpkgs {
        inherit system;
      };
    in
    {
      packages.${system}.default = pkgs.rustPlatform.buildRustPackage {
        pname = "hora";
        version = "0.1.1";

        src = ./.;

        cargoLock.lockFile = ./Cargo.lock;

        doCheck = false;

        nativeBuildInputs = with pkgs; [
          pkg-config
        ];
      };

      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer
          pkg-config
        ];

        packages = with pkgs; [
          sqlite
        ];
      };
    };
}
