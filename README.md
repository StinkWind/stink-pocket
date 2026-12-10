![STINK.POCKET — retro terminal crypto wallet release artwork](assets/stink-pocket.webp)

# STINK.POCKET

**STINKWIND // CRYPTO TOOLS** · Hardened edition · v0.7.1-STK · source update 2026-12-10

A terminal-first self-custody cryptocurrency wallet for Linux, adapted from [HODL v0.7.1](https://github.com/kryptic-sh/hodl/tree/v0.7.1). Rust + Ratatui. No full-node sync required; network endpoints provide chain data.

[Installation](INSTALL.md) · [Security model and limitations](SECURITY.md) · [Release notes](RELEASE_NOTES.md) · [Initial tagged release](https://github.com/StinkWind/stink-pocket/releases/tag/v0.7.1-STK)

| Feature | Description |
| --- | --- |
| Wallet management | Startup wallet manager: create, restore, unlock, rename and remove named BIP-39 wallets. |
| Send / receive | Build, sign and broadcast supported transactions; display receiving addresses, QR codes and chain-specific pixel art. |
| Balance monitoring | View supported chain balances; configured ERC-20/BEP-20 token balances. |
| Local vault | Argon2id and ChaCha20-Poly1305 encrypted seed storage. |
| STINK.BOOT | Typed ASCII skull, phosphor raster, acquisition meter and release metadata; any key skips the animation. |

## Supported networks

Bitcoin (including testnet), Litecoin, Dogecoin, Bitcoin Cash, NavCoin, Ethereum, BNB Smart Chain and Monero, as implemented by upstream HODL. Endpoint availability and chain-specific behavior vary; live transactions on every network have not been verified for this fork.

## What's changed

- Native startup wallet manager with typed deletion confirmation and duplicate-name checks.
- Chain-specific pixel art below receiving QR codes, with compact layouts on small terminals.
- Rebranded terminal interface and command help as STINK.POCKET.
- Restored Electrum TLS handshake signature verification while retaining trust-on-first-use certificate pinning.
- Private new vault files (0600 on Unix), restrictive new wallet directories (0700), unique temporary file, synced write and no-clobber persistence.
- Bounded vault KDF resource parameters; zeroizing wrappers for derived keys and encoded/decrypted plaintext buffers.
- Shared STINK.BOOT visual standard. The progress meter represents the intro animation, not a wallet or security scan.

## Build and run

Install Rust 1.95 and native build dependencies (see [INSTALL.md](INSTALL.md)).

```sh
cargo build --locked --release -p hodl
mkdir -p "$HOME/.local/bin"
install -m755 --backup=numbered target/release/hodl "$HOME/.local/bin/stink-pocket"
stink-pocket --version
stink-pocket
```

On first launch, choose **Create New Wallet** and enter a unique name, or choose **Restore Wallet** if you already have a recovery phrase. The repository contains no pre-created wallet or user profile. Use Esc to return from the lock screen (twice from password-entry mode).

The compiled upstream package version remains 0.7.1; `v0.7.1-STK` identifies this downstream source release. Existing HODL config, vault paths and keyring service identifiers intentionally remain compatible. Do not run both programs against the same wallet concurrently. Back up and verify recovery before upgrading.

## Safety

Experimental downstream build; not independently audited. Network providers can observe requests and supply misleading data. Self-custody does not guarantee anonymity or protection against a compromised host. Test with disposable wallets/testnet before committing funds. Never use public test mnemonics, or share a recovery phrase, password, private key, vault or wallet logs.

## Attribution and licence

Based on [kryptic-sh/hodl](https://github.com/kryptic-sh/hodl), v0.7.1 (upstream release 2026-05-06, commit `f34cf0e3b41e7f94be887deb3e884b513c6cdb55`). Original copyright (c) 2026 mxaddict. MIT licence retained in full. STINK.POCKET is an independent downstream adaptation, not an official upstream release.
