{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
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
    flake-utils
  }:
  flake-utils.lib.eachDefaultSystem (system:
	  let
	    inherit system;
	    pkgs = import nixpkgs {
		    inherit system;
		    overlays = [ esp-dev.overlays.default rust-overlay.overlays.default ];
				config.permittedInsecurePackages = [
		      "python3.13-ecdsa-0.19.1"
		    ];
	    };
	    toolchain = pkgs.rust-bin.fromRustupToolchainFile ./toolchain.toml;
		in {
	    devShells.default = pkgs.mkShell {
	    	nativeBuildInputs = [
	      	toolchain
				];

	      packages = [
	        pkgs.rust-analyzer-unwrapped
	        pkgs.cargo-watch
	       	pkgs.esp-generate
	        pkgs.espflash
	       	pkgs.probe-rs-tools
	        pkgs.usbutils
	        pkgs.glasgow
	        pkgs.espup
	        pkgs.esp-idf-full
	        pkgs.rustup
	        pkgs.libusb1
	      ];

	      shellHook = ''
		      . /Users/user/export-esp.sh
	      '';
	      # RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
	    };
	  }
  );
}
