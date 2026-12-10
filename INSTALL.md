# Installation

Source release targeting Linux; tested with the installed Rust 1.95.0 toolchain. Other platforms supported by upstream are not verified for this fork. On Fedora, typical build prerequisites include `gcc`, `gcc-c++`, `make`, `pkgconf-pkg-config`, `openssl-devel` and `dbus-devel`. Install missing native packages using your distro package manager; Rust toolchain is pinned in `rust-toolchain.toml`.

```sh
git clone https://github.com/StinkWind/stink-pocket.git
cd stink-pocket
cargo build --locked --release -p hodl
mkdir -p "$HOME/.local/bin"
install -m755 --backup=numbered target/release/hodl "$HOME/.local/bin/stink-pocket"
```

Ensure `~/.local/bin` is on PATH. Run `stink-pocket` to open the Wallet Manager. Choose Create New Wallet, enter a unique name, and follow the recovery-phrase and vault-password prompts. Restore Wallet uses an existing recovery phrase. Unlock Wallet lists locally existing vaults; Manage Wallets handles renaming and confirmed removal. CLI commands remain available via `stink-pocket --help`. Close other sessions using a wallet before renaming or removing it. Never paste recovery words into shell commands. Configure `[ui] splash = false` in the existing HODL config to disable the intro.

Compatibility: the upstream HODL data/config namespaces and keyring service remain deliberately unchanged. Back up existing encrypted vaults and confirm recovery before migrating. The install command keeps a numbered backup of an existing executable; review any existing installation before updating. Removing only the installed `stink-pocket` executable leaves wallets and configuration intact; do not delete any wallet state to uninstall.

Tests: `cargo test --locked --workspace`. Source builds are provided; no platform package, installer, signed binary or reproducible-build claim is included.

## Fresh, isolated profile

No wallet, recovery phrase, password, keyring entry, personal config, scan cache or host-specific launcher is shipped. On a clean user account the wallet list starts empty. If you already run HODL and want an independent data/config profile, launch with separate XDG directories (leave keyring auto-unlock disabled because its service identifier is shared):

```sh
XDG_DATA_HOME="$HOME/.local/share/stink-pocket-profile" \
  XDG_CONFIG_HOME="$HOME/.config/stink-pocket-profile" stink-pocket
```

Use the same environment every time you open this isolated profile. Keep the recovery phrase offline; removing a vault without a recoverable backup may permanently lose access to funds.
