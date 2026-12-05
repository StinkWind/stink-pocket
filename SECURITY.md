# Security policy and limitations

This downstream fork is not independently audited, and no guarantee of wallet safety is made. Use testnet/disposable wallets first. An encrypted local vault does not protect against malware, compromised terminals, malicious dependencies or access while unlocked. Optional OS keyring auto-unlock stores a bearer credential. Protect the recovery phrase offline and never use published test vectors as wallets.

The Electrum hardening verifies handshake signatures but retains TOFU pinning; first contact is not authenticated by a trusted CA in that mode. A malicious or unreliable endpoint can observe queries, misrepresent chain data or disrupt service. Monero light-wallet servers have additional privacy implications; inspect the upstream protocol and endpoint configuration before use. Do not infer anonymity from local key storage.

New vault permissions and no-clobber creation do not retroactively repair permissions on existing files. KDF resource limits can reject vaults made with higher parameters. Zeroizing selected buffers reduces exposure but is not proof that every secret copy is wiped. No new cryptographic scheme is introduced.

Report suspected vulnerabilities privately through GitHub's private vulnerability reporting feature if available; otherwise request a private contact channel without disclosing exploit details or secrets in an issue. Never attach a real wallet, recovery phrase, key, password, transaction history or logs. Include a minimal synthetic reproduction and version.
