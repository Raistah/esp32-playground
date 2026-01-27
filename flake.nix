{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    esp-dev = {
	    url = "github:mirrexagon/nixpkgs-esp-dev";
	    inputs.nixpkgs.follows = "nixpkgs";
		};
		rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = {
    self,
    nixpkgs,
    esp-dev,
    rust-overlay,
  }: let
    system = "aarch64-darwin";
    pkgs = import nixpkgs {
	    inherit system;
	    overlays = [ esp-dev.overlays.default rust-overlay.overlays.default ];
			config.permittedInsecurePackages = [
	      "python3.13-ecdsa-0.19.1"
	    ];
    };
    toolchain = pkgs.rust-bin.fromRustupToolchainFile ./toolchain.toml;
  in {
    devShells.${system}.default = pkgs.mkShell {
      buildInputs = [
      	pkgs.esp-idf-full
      ];

      packages = [
      	toolchain
        pkgs.rust-analyzer-unwrapped
        pkgs.cargo-watch
       	pkgs.esp-generate
        pkgs.espflash
       	pkgs.probe-rs-tools
      ];

      # RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
    };
  };
}
