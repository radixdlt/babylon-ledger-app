# Changelog

All notable changes to this project are documented in this file.

## [0.8.0]

### Added
- On-device subintent hash calculation: new commands `SignPreAuthRawEd25519` (INS `0xA3`) and
  `SignPreAuthRawSecp256k1` (INS `0xA4`). The wallet sends the whole subintent, the device decodes it,
  calculates the hash itself and signs it (the existing `0xA1`/`0xA2` commands sign a hash computed by
  the host).
- Support for Ledger Stax, Ledger Flex and Ledger Apex P (Nano Gen5).
- `GetDeviceModel` codes for the new devices: `03` Flex, `04` Stax, `05` Apex P
  (`01` Nano S Plus and `02` Nano X unchanged, `00` reserved for Nano S).
- Address verification can now be rejected on the device: the app answers `0x6E04` (UserCancelled)
  and returns no address. Before, the address was always returned.
- When a request needs blind signing and blind signing is disabled, the device explains it and offers
  "Go to settings" (opens the app settings) or "Reject transaction".
- Status screens at the end of every review (signed / rejected / address verified).

### Changed
- Pre-authorizations (hash and raw) with blind signing disabled are rejected with the first packet
  with `0x6E38` (before: `0x6E72` after the last packet). Non-decodable transactions in summary mode
  still answer `0x6E38` after the last packet.
- User interface rewritten with NBGL on every device (`nano_nbgl` on Nano S Plus and Nano X):
  home, settings, address verification, ownership proof (ROLA), pre-authorization hash and
  transaction review.
- Transactions are reviewed in streaming mode; rejecting in the middle of a review stops the
  signing (`0x6E50`, as before).
- Pre-authorization and blind transaction reviews start with Ledger's blind signing warning.
- Settings stored with the SDK NVM settings (one byte per setting). Default values unchanged
  (verbose mode and blind signing off). Settings are reset when the app is updated.
- `ledger_device_sdk` 1.47.1, built on the built-in Rust targets, toolchain pinned to
  `nightly-2026-09-15`.
- Final app icons for every device, generated with Ledger's icon tools from the official Radix logo.
- Ragger tests rewritten for NBGL on the five devices, with new golden snapshots.

### Removed
- Nano S support.
- BAGL user interface.

### Fixed
- Compiler warnings and Clippy lints (`cargo ledger clippy <device> -- -- -Dwarnings` is clean on
  every device).
