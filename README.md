# Radix Babylon Ledger App

Ledger app for the Radix Babylon network.

Supported devices: **Nano S Plus, Nano X, Stax, Flex and Apex P** (Ledger Nano Gen5).
Nano S is no longer supported (last version with Nano S support: 0.7.x).

The user interface is built with NBGL on every device (`nano_nbgl` on Nano S Plus and Nano X).

## Branching Policy
This repository follows quite traditional branching policy:
- `main` contains the current released version
- `develop` collects all changes planned for inclusion into the next release

## Changes Summary
See [CHANGELOG.md](CHANGELOG.md). Changes that need work outside this repository (wallets, Connector
extension, Sargon, Ledger app database) are listed in [doc/NBGL_MIGRATION.md](doc/NBGL_MIGRATION.md).

## Build

Simplest way to build app is to use [application builder container](https://github.com/LedgerHQ/ledger-app-builder) provided by Ledger.
In particular, most convenient variant is the one which enables testing along with the building.
For convenience, one can use script provided in the project root directory:

```shell
run-dev-tools.sh
```

The toolchain is pinned in `rust-toolchain.toml`, and the app is built on the built-in Rust targets
(`builtin_target = true` in `Cargo.toml`).

Once container is running, build the application for each device:

```shell
cargo ledger build nanosplus
cargo ledger build nanox
cargo ledger build stax
cargo ledger build flex
cargo ledger build apex_p
```

`build-nanosplus.sh` and `build-nanox.sh` are kept as shortcuts for the Nano devices.

## Tests

### Functional tests (Ragger + Speculos)

Change directory inside container to the one where tests are residing:

```shell
cd ragger_tests
```

Then run tests for each target:

```shell
./test-nanosplus.sh
./test-nanox.sh
./test-stax.sh
./test-flex.sh
./test-apex_p.sh
```

Navigation is shared by all tests in `ragger_tests/navigation.py`. Golden snapshots live in
`ragger_tests/snapshots/<device>/`. After a deliberate UI change, regenerate them with
`./test-<device>.sh --golden_run` and review the new images before committing them.

### Unit tests

```shell
./host-tests.sh
```

Runs the unit tests of `sbor` and `simple-bigint` on the host.

### Lints

The Ledger guidelines enforcer runs Clippy on every device with warnings as errors:

```shell
cargo ledger clippy <device> -- -- -Dwarnings
```

## Local Build Environment Setup

This type of setup in details described [here](https://github.com/LedgerHQ/app-boilerplate-rust).

## Development Device Setup

> ☣️ ONLY Use a dedicated Ledger device for development. Don't use one with "funds on".

The device used for development is configured with specific seed phrase, so generated keys could be predicted.
This is necessary for testing purposes. The same seed phrase is used by the Ragger tests
(`ragger_tests/conftest.py`).

The steps below are for Nano devices (buttons). On Stax, Flex and Apex P, reset the device from its settings
and restore it with the same seed phrase.

#### Hardware Reset (needed only if device was in use)

In order to reset device to factory defaults, follow steps below:

- Plug device and enter PIN to unlock
- Enter Setting
- Navigate to "Settings" menu and long press both buttons
- Select Settings -> Security -> Reset device
- Press right button until "Reset device" text appears
- Press both buttons to confirm choice
- Enter PIN to confirm hardware reset

#### Enter Recovery Mode

> ⚠️ Recovery mode could be entered only if device is brand new or after hardware reset. If device fails to enter
> recovery mode (shows PIN entry screen shortly after `Recovery` message), then device must be reset to factory settings.

- Unplug device, press right button and while keeping it pressed, plug device back.
- Wait until "Recovery" word appears and release right button

#### Load development seed phrase and PIN

Use following command to load development seed phrase and set PIN on the development device to `5555`:

```shell
python3 -m ledgerblue.hostOnboard --apdu --id 0 --prefix "" --passphrase "" --pin 5555 --words "equip will roof matter pink blind book anxiety banner elbow sun young"
```

The process takes some time (few minutes) to finish. Once process finishes, device is ready to use for testing/development purposes.

## License

This project is licensed under the Apache 2.0 License - see the [LICENSE](LICENSE) file for details.
