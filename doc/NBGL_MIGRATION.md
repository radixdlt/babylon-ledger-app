# Version 0.8.0: NBGL migration and new devices — notes and follow-up work

This document lists what changed for the integrators of the app and what has to be done **outside this
repository** before Stax, Flex and Apex P can be used with the Radix wallets.

## 1. Device model (`GetDeviceModel`, CLA `0xAA`)

| Code | Device |
|------|--------|
| `00` | Nano S (reserved, no longer built; older profiles may contain it) |
| `01` | Nano S Plus |
| `02` | Nano X |
| `03` | Flex (new) |
| `04` | Stax (new) |
| `05` | Apex P / Ledger Nano Gen5 (new) |

Codes are ordered from the smallest to the largest device. Existing codes did not change.

## 2. Status words that changed or are new for clients

| Situation | Status word | Notes |
|-----------|-------------|-------|
| User rejects a signature (ROLA, pre-auth, transaction) | `0x6E50` | Unchanged |
| User rejects address verification | `0x6E04` (UserCancelled) | **New.** Before 0.8.0 the address was always returned |
| Pre-authorization (hash `0xA1`/`0xA2` or raw `0xA3`/`0xA4`) with blind signing disabled | `0x6E38` | **Changed** (develop, early check): answered with the first packet; before it was `0x6E72` after the last one. The device shows an explanation |
| Non-decodable transaction with blind signing disabled | `0x6E38` | Unchanged; the device now shows an explanation |

## 3. New commands

| INS (CLA `0xAA` path, `0xAB` continuation, `0xAC` last) | Command |
|------|---------|
| `0xA3` | `SignPreAuthRawEd25519`: sign a pre-authorization from the full subintent (hash calculated on the device) |
| `0xA4` | `SignPreAuthRawSecp256k1`: same, secp256k1 |

They come from the `develop` branch (on-device subintent hash calculation) and are part of 0.8.0.
Clients that want the device to compute the subintent hash must send the subintent with these commands
instead of `0xA1`/`0xA2`.

## 4. Work needed outside this repository

### Sargon (`radixdlt/sargon`)
- Add the new models to `LedgerHardwareWalletModel`
  (`crates/factors/.../ledger_hardware_wallet_model.rs`): Flex (`03`), Stax (`04`), Apex P (`05`).
- Serde names and tests for the new variants. The model is stored in the user profile, so the new
  values must be accepted when a profile is loaded.

### Connector extension (`radixdlt/connector-extension`)
- `src/ledger/wrapper/ledger-wrapper.ts`: the `ledgerModel` map only knows `00`, `01` and `02`; add
  `03`, `04` and `05`.
- `src/ledger/schemas.ts`: extend the zod `ledgerDeviceModel` schema with the new models.
- Check how a rejected address verification (`0x6E04`) is handled; it did not exist before.

### Wallets (iOS / Android)
- Check how the device model is displayed and that the new models have a name.

These changes must be released before, or together with, version 0.8.0 of the app; otherwise a
Stax, Flex or Apex P device is not recognized by the wallet.

### Ledger
- **Ledger app database** (`LedgerHQ/ledger-app-database`, `app-load-params-db.json`): add the Apex P
  target, as required by Ledger's Nano Gen5 porting guide. Without it the `app_load_params` step of
  the `guidelines_enforcer` workflow fails.
- **Ledger Live (Manager) icon:** delivered to Ledger with the submission, not stored in this
  repository (RGB, white pictogram, Ledger template).
- **Blind signing guidelines:** confirm with Ledger that the blind signing disabled screen
  ("This transaction cannot be clear-signed" + "Go to settings" / "Reject transaction") matches
  their current requirements.

## 5. Known SDK issues (reported upstream / to watch)

- **Apex P, address verification QR view:** the last line of the address under the QR code is cut
  at half height. The main review page shows the full address. This is the NBGL layout of the C SDK;
  check with a newer SDK before release and report it to Ledger if it is still there.
- **`NbglStreamingReview::next`** always gives NBGL a skip callback; on Nano devices NBGL then shows
  "press both to skip", which comes back as a rejection. The app uses `continue_review` (deprecated
  in SDK 1.47.1) on purpose. If a future SDK removes it, a `next` without skip is needed.
- **Nano settings descriptions** must fit in two lines, otherwise NBGL draws neither the
  description nor the Enabled/Disabled state (`nbgl_layoutAddSwitch`). The Nano descriptions are
  shorter than the touch ones for this reason (`src/xui/menu.rs`).

## 6. Implementation notes

- All transaction output (instructions in verbose mode, fee, transfer summary, hash) goes through
  `src/xui/titled_message.rs`, which drives the streaming review. The review starts with the first
  field, so in summary mode the blind signing warning is only added when needed.
- The home screen is redrawn only when a review is finished (signed, rejected, or aborted with an
  error). Redrawing it in the middle of a streaming review breaks the review on touch devices.
- Heap: the UI was tested on Nano X with `HEAP_SIZE=2048` (the limit imposed by the SDK when ML-DSA
  is enabled) without issues.
- App icons: `icons/source/` contains the source logo; icons are generated with
  `LedgerHQ/embedded-application-tools` (`icons/resize_icon.sh`).
