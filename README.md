A small utility for tracking your activity.

## Installation

### Manual installation

You need a Rust toolchain with cargo.

```sh
git clone https://github.com/InvalidSyntax443/hora.git
cd hora
cargo build --release
```

The compiled file is located in target/release/

### NixOS

Add to flake.nix

```nix
niri_tracker.url = "github:InvalidSyntax443/hora;
```

Then into their own packages

```nix
environment.systemPackages = [ inputs.hora.packages.x86_64-linux.default ];
```

```nix
home.packages = [ inputs.hora.packages.x86_64-linux.default ];
```
