{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

        buildInputs = with pkgs; [ ] ++ (lib.optionals stdenv.isDarwin [ libiconv ]);

        nativeBuildInputs = with pkgs; [ rustToolchain ];

        defaultPkg = pkgs.rustPlatform.buildRustPackage {
          pname = "znailmail";
          version = "0.1.0";

          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          inherit nativeBuildInputs buildInputs;

          meta = with pkgs.lib; {
            homepage = "https://github.com/nejucomo/znailmail";
            license = licenses.mit;
            maintainers = [ ];
          };
        };
      in
      {
        packages.default = defaultPkg;

        devShells.default = pkgs.mkShell {
          inputsFrom = [ defaultPkg ];

          buildInputs = with pkgs; [
            cargo-shear
            # pkg-config
            rust-analyzer
            rustToolchain
            taplo
          ];

          shellHook = ''
            export PKG_CONFIG_PATH="${pkgs.lib.makeSearchPath "lib/pkgconfig" buildInputs}"
          '';
        };
      }
    );
}
