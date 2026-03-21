## Installation via nix

1. Run nix shell 
	```bash
	nix develop
	```

2. Install toolchain for esp
	```bash
	espup install
	```

3. To actually use espup nix should be able to run dynamically linked binaries, so add this to your nix config
	```nix
	programs.nix-ld.enable = true;
	```
