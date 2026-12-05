# Installation

Source release targeting Linux; tested with the installed Rust 1.95.0 toolchain. Other platforms supported by upstream are not verified for this fork. On Fedora, typical build prerequisites include `gcc`, `gcc-c++`, `make`, `pkgconf-pkg-config`, `openssl-devel` and `dbus-devel`. Install missing native packages using your distro package manager; Rust toolchain is pinned in `rust-toolchain.toml`.

```sh
git clone https://github.com/StinkWind/stink-pocket.git
cd stink-pocket
git checkout v0.7.1-STK
cargo build --locked --release -p hodl
install -Dm755 target/release/hodl "$HOME/.local/bin/stink-pocket"
```

Ensure `~/.local/bin` is on PATH. Use `stink-pocket --help` for commands, `stink-pocket init` to create and `stink-pocket restore` to restore. Bare invocation opens the default vault or onboarding if absent. Never paste recovery words into shell commands. Configure `[ui] splash = false` in the existing HODL config to disable the intro.

Compatibility: the upstream HODL data/config namespaces and keyring service remain deliberately unchanged. Back up existing encrypted vaults and confirm recovery before migrating. A new install must not overwrite an existing executable without review. Removing only the installed `stink-pocket` executable leaves wallets and configuration intact; do not delete any wallet state to uninstall.

Tests: `cargo test --locked --workspace`. Source builds are provided; no platform package, installer, signed binary or reproducible-build claim is included.
