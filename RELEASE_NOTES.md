# Main branch — 10 December 2026

- Native startup wallet manager: unlock, create, restore, rename, and remove named wallets.
- Explicit typed deletion confirmation; duplicate and invalid names rejected.
- Rename preserves encrypted vault contents and rebuilds scan cache; disable auto-unlock first.
- Chain-specific pixel artwork below receiving QR codes, with compact fallback.
- No pre-created wallets, personal configuration, keys or host-specific launchers included.

The existing v0.7.1-STK tag remains the original release. This update is on main; the runtime version remains 0.7.1.

# v0.7.1-STK — 6 December 2026

Initial STINK.POCKET downstream source release, based on HODL v0.7.1 (6 May 2026). The runtime package version remains 0.7.1.

- STINK.POCKET branding and STINK.BOOT optical acquisition intro.
- Electrum TLS handshake proof-of-key verification with existing TOFU policy.
- Restrictive permissions for newly created Unix vaults/directories, unique temp files, synced writes and no-clobber persistence.
- KDF resource bounds and zeroizing wrappers for selected secret buffers.
- Retained upstream storage/keyring compatibility and MIT licence.

No independent security audit, live multi-chain transaction verification or cross-platform certification. Source release only; no private wallet state or host-specific configuration included.
