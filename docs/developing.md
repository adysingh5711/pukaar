# Developing Pukaar

How to test the rules engine, build and test the chain program, read the scripts table, try Pukaar from source, find your way around the repository, contribute and make a release. [Back to the README](../README.md).

This page is for people who want to change Pukaar or ship a release. You will learn how to run the tests, start the app from source and find your way around the code.

## Your first contribution in five steps

1. Clone the repository and open it in a terminal.
2. Run `cargo test` in `modules/pukaar_core/rust-lib/logic`. You need Rust and nothing else. See [Run the tests](#run-the-tests).
3. Run `scripts/demo.sh --clean` from the repository root. It needs Nix and opens two Pukaar windows.
4. Make a small change, then run `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` again.
5. Open a pull request. See [Contributing](#contributing) for the rules.

## Prerequisites

| Tool | Version | Needed for | Source |
|---|---|---|---|
| Rust (`rustup`) | Stable. The logic crate has no pinned version, and CI uses the stable toolchain | Rules engine tests, `cargo fmt`, `cargo clippy` | `.github/workflows/ci.yml` |
| Rust nightly and `cargo-fuzz` | Nightly | The `decode` fuzz target | `.github/workflows/ci.yml` |
| Nix with flakes | Any recent version | `scripts/demo.sh`, `scripts/window.sh`, `scripts/build-lgx.sh`, the screenshot scripts | `modules/*/flake.nix` |
| `logos-module-builder` | 0.3.1 | Module packaging | `modules/pukaar_core/flake.nix` |
| `delivery_module` | v0.3.0-rc.2 | Transport | `modules/pukaar_core/flake.nix` |
| Logos Basecamp | 0.3.1 | Running the packages | `modules/pukaar_ui/flake.nix` |
| Rust 1.98.1 | Pinned | The Nix build of `pukaar_core` | `modules/pukaar_core/metadata.json` |
| Rust 1.98.1 | Pinned | `programs/pukaar_sites` host build | `programs/pukaar_sites/rust-toolchain.toml` |
| Rust 1.92.0 | Pinned | `programs/pukaar_registry`, the older program | `programs/pukaar_registry/rust-toolchain.toml` |
| `cargo-risczero` 3.0.5 and Docker | 3.0.5 | `programs/pukaar_sites/build.sh`, which builds the guest | `programs/pukaar_sites/build.sh` |
| `logos-scaffold` (`lgs`), RISC Zero toolchain | See [Install and run](install-and-run.md#build-from-source) | The older `pukaar_registry` program | `programs/pukaar_registry/README.md` |
| `gh`, `jq`, `python3` and the `lgx` tool | Any recent version | `scripts/release.sh` and the CI `version` job | `scripts/release.sh`, `.github/workflows/ci.yml` |

## Run the tests

Run the rules engine tests from the logic crate. You need Rust and nothing else.

```bash
cd modules/pukaar_core/rust-lib/logic
cargo test                                   # 290 tests when last counted
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo +nightly fuzz run decode -- -max_total_time=60   # needs cargo-fuzz
```

CI runs `cargo test`, `cargo clippy` and the 60 second fuzz run. CI does not run `cargo fmt --check`, so run it yourself.

To check the screenshots against fixture data, run `scripts/ui-shots.sh` or `scripts/ui-shots-chain.sh`. Both need Nix and exit non-zero on any QML warning.

To check a built core package, run `scripts/check-core-lgx.sh path/to/core.lgx`.

The `programs/pukaar_sites` program has its own scripts. See [Build and test the chain program](#build-and-test-the-chain-program).

## Build and test the chain program

The app calls the `pukaar_sites` program. Build the guest first, because a host build never rebuilds it.

```bash
cd programs/pukaar_sites
./build.sh                       # Docker build of the guest into pukaar_sites.bin
./build.sh --fast                # native dev build, no Docker. Dev chain only, never the testnet
tests/local.sh                   # every instruction, on the local sequencer
tests/local-anchor.sh            # deploy, create a site and anchor twice, on the local sequencer
I_APPROVE_TESTNET_WRITE=1 tests/testnet.sh   # the same happy path on the public testnet. It sends paid transactions
```

The local scripts need a local LEZ sequencer. Start it with `scripts/lez-local.sh start`. The testnet script refuses to run unless `I_APPROVE_TESTNET_WRITE=1` is set. The default program ID and RPC address are in [Deployments](how-it-works.md#deployments).

The older `programs/pukaar_registry` program has one anchor instruction. The app does not call it. Its deploy record is in [`ANCHOR.md`](../programs/pukaar_registry/ANCHOR.md).

## Try it from source

```bash
scripts/demo.sh --clean        # two Pukaar windows, admin and resident, built from source with Nix
scripts/window.sh <name>       # one more window as a new or existing person. It never deletes data
```

Each window keeps its data in a directory in `PUKAAR_DEMO_DIR`, and the default is `~/.local/share/pukaar-demo`. `--clean` deletes only the `resident-a` and `steward-b` directories there.

## What each script does

All scripts are in `scripts/`. Run them from the repository root.

| Script | What it covers | Needs |
|---|---|---|
| `demo.sh [--clean]` | Opens two Pukaar windows, one admin and one resident, built from source | Nix |
| `window.sh [name]` | Opens one more window. A new name is a new person, an existing name reopens, and no name makes a fresh person. It never deletes data | Nix |
| `basecamp.sh <name>\|default` | Opens Logos Basecamp with its own profile. It never deletes data | macOS, Basecamp in `/Applications` |
| `build-lgx.sh core\|ui\|all [--dry-run]` | Builds the `.lgx` packages for this computer into `dist/`, with a status file and logs in `dist/pukaar-build-logs` | Nix |
| `check-core-lgx.sh <core.lgx>` | Checks that every variant of a core `.lgx` that this host can check will load | `tar`, `nm` or `readelf` |
| `release.sh v<version> [<dir>]` | Merges the three platform builds, signs, verifies and rebuilds `public/install/index.json`. It uploads nothing | `lgx`, `gh`, the signing key |
| `ui-shots.sh [out dir]` | Offscreen screenshots of every page, state and theme against fixture data | Nix |
| `ui-shots-chain.sh [out dir]` | Offscreen screenshots of the connection status, light and dark | Nix |
| `lez-local.sh start\|stop\|status` | Starts, stops or checks a local LEZ sequencer. It has paths set for the author's machine, so set `LEZ` and `LEZ_HOMES` first | A LEZ checkout |
| `lez-testnet.sh` | A guarded wallet for the public LEZ testnet. It refuses writes unless `I_APPROVE_TESTNET_WRITE=1` is set | `wallet` |
| `storage-direct.sh a\|spr\|b\|check` | Prints commands for a local two-node Storage test. It reads the two Basecamp logs | macOS |

`ui-shots.qml` and `ui-shots-chain.qml` hold the fixture data that the two screenshot scripts load.

## Repository layout

```
modules/pukaar_core/
  rust-lib/               the Logos module crate
    logic/                pukaar_logic: every rule, tested with plain cargo,
                          nested here so the Nix build's crate-dir staging
                          sees it (single source of truth, no copy)
      src/event.rs        signed envelope, strict decode
      src/store.rs        per-author chains, pending buffer, deterministic fork choice + evidence
      src/checkpoint.rs   Merkle root, checkpoint signature, verification
      src/sync.rs         Wire enum, heads-based anti-entropy
      src/reducer.rs      state machine → State
      src/node.rs         one participant: publish/receive + JSON views
      src/persist.rs      atomic on-disk replica, leave/rejoin
      src/identity.rs     password-sealed identity export/import
      src/chain.rs, rpc.rs, writes.rs, queue.rs, ops.rs   LEZ reads, writes and the checks before a write
      src/fetch.rs, profile.rs, showcase.rs, meet.rs, chatbook.rs, joinreq.rs, lezkey.rs   see How it works for the full table
      tests/              event, store, checkpoint, sync, lifecycle, convergence, persist, identity, chain_roles, discovery, chain_live
        fixtures/         recorded LEZ account JSON and a profile vector
      fuzz/               cargo-fuzz decode target
    src/lib.rs            Logos glue: PukaarCoreModule trait + delivery_module wiring
    src/chat.rs, storage.rs, wallet.rs   bridges to chat_module, storage_module and the LEZ wallet
modules/pukaar_ui/Main.qml  the QML UI (one call funnel, shared components, one colour palette)
programs/pukaar_sites/     the program the app calls (LEZ)
  rules/                   the rules as plain Rust, shared with the app
  guest/                   thin adapter that runs the rules as a LEZ program
  runner/                  command-line client for the program
  tests/                   local.sh, local-anchor.sh and testnet.sh
programs/pukaar_registry/  the first program, with one anchor instruction. The app does not call it
  README.md                logos-scaffold template guide: build, deploy, IDL
  ANCHOR.md                localnet deployment and first anchor record
scripts/                   see "What each script does"
public/brand/              Pukaar logos (SVG, PNG)
public/images/             README screenshots
LICENSE-MIT, LICENSE-APACHE  the two licences
THIRD_PARTY_LICENSES       Lucide icon licence
.github/workflows/ci.yml   tests, clippy, 60 s fuzz smoke run, version match
```

## Tech stack

| Layer | Choice |
|---|---|
| Logic | Rust (`ed25519-dalek` 2.1, `postcard` 1.1, `sha2` 0.10, `serde`, `serde_json`, `hex`, plus `argon2` 0.5 and `chacha20poly1305` 0.10 for the identity backup) |
| Module packaging | Nix flakes, `logos-module-builder` 0.3.1, portable `.lgx` |
| Transport | `delivery_module` v0.3.0-rc.2 (Reliable Channels) |
| UI | Qt 6 QML (Controls Basic) inside Logos Basecamp 0.3.1, [Lucide](https://lucide.dev) icons |
| Chain | LEZ (wallet crate v0.3.1), RISC Zero zkVM, `logos-scaffold`. The older `pukaar_registry` also uses SPEL (`lez-framework`) |
| CI | GitHub Actions: `cargo test`, `clippy -D warnings`, `cargo-fuzz` smoke run, `version` job. If the two `metadata.json` versions differ or a `v*` tag does not match them, the `version` job fails |

## Project status

| Component | Path | Status |
|---|---|---|
| Rules engine (`pukaar_logic`): events, chains, reducer, sync, checkpoints, persistence, identity backup | `modules/pukaar_core/rust-lib/logic/` | **Done.** 290 tests, clippy `-D warnings` clean, fuzzed in CI |
| Sites program (`pukaar_sites`) on LEZ: members, roles, file pointers and checkpoints | `programs/pukaar_sites/` | **Done.** Deployed on the LEZ testnet. The app uses it by default. See [Deployments](how-it-works.md#deployments) |
| Older checkpoint registry (`pukaar_registry`) | `programs/pukaar_registry/` | Deployed and anchored once on localnet ([record](../programs/pukaar_registry/ANCHOR.md)). The app does not call it |
| Logos core module (`pukaar_core`), a Rust cdylib plus Delivery glue | `modules/pukaar_core/` | **Done.** Runs in the standalone Logos host and inside Basecamp 0.3.1 |
| QML UI module (`pukaar_ui`) | `modules/pukaar_ui/` | **Done.** Home, Issue Tracker, Report, History, People, Messages, Meetings, Showcase, Places, Profile and Integrity pages. History and Places are tables, with super admin and admin controls on People and Places. Offscreen screenshot harness (`scripts/ui-shots.sh`) |
| Demo scripts and signed `.lgx` packages for Basecamp 0.3.1 | `scripts/`, [releases](https://github.com/adysingh5711/pukaar/releases) | **Done.** Packages signed with `lgx` (see [Security](security.md)) |
| LAN relay and offline three-laptop dry run | | To be added in later version |

## Contributing

Issues and pull requests are welcome. Before opening a PR, run `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` in `modules/pukaar_core/rust-lib/logic`. CI runs the tests and clippy, but CI does not run `cargo fmt --check`. Changes to the wire format must keep `Body` append-only.

Contribution guidelines and code of conduct: to be added in later version.

## Make a release

<details>
<summary>Release steps</summary>

Before you start, read [Prerequisites](#prerequisites). A release has two files, `pukaar-core.lgx` and `pukaar-ui.lgx`, and a `SHA256SUMS` file. Each `.lgx` holds three builds: `darwin-arm64` (Apple silicon Mac), `linux-amd64` and `linux-arm64`. The Mac makes the macOS build. The CI `lgx` job makes the two Linux builds when you push a `v*` tag. `scripts/release.sh` merges the three builds into one file per module (`lgx merge`), signs it, and checks it.

You need: the `lgx` tool in `./lgx` (`nix build 'github:logos-co/logos-package#lgx' --out-link ./lgx`), the signing key `publisher.jwk` in `~/.config/pukaar-keys` (it never goes in the repo), and `gh` logged in to GitHub.

1. Set the same `version` in `modules/pukaar_core/metadata.json` and `modules/pukaar_ui/metadata.json`, then commit.
2. Tag the commit as `v<version>` and push the tag. CI starts. The `version` job fails if the tag and the two versions differ. The `lgx` job builds the Linux packages (this takes a long time).
3. On the Mac, with the tag checked out, build the macOS packages into `dist/` with `scripts/build-lgx.sh all`.
4. When CI is green, run `scripts/release.sh v<version>`. It downloads the Linux builds from the CI run of the tag. If you downloaded them yourself, give their directory as the second argument (it holds `lgx-linux-amd64/` and `lgx-linux-arm64/`).
5. On GitHub, make a release from the tag. Attach the three files in `dist/release/`, and nothing else.
6. Commit `public/install/index.json` and push. Do this after step 5, because the index points at the release files.

```bash
git tag v<version> && git push origin v<version>
scripts/build-lgx.sh all
scripts/release.sh v<version>              # or: scripts/release.sh v<version> <dir with the CI artifacts>
gh release create v<version> dist/release/*
git add public/install/index.json && git commit -m "release: publish v<version> package index" && git push
```

`scripts/release.sh` stops with an error, and writes nothing, if:

- A build is missing, or holds the wrong platform.
- A package version, a `metadata.json` version and the tag do not all agree.
- The macOS UI build in `dist/` is not the tagged `Main.qml` (an old build).
- `lgx verify` does not accept the signature, or the signer is not in `trustedSigners` in `public/install/logos-repo.json`.

It works in a temporary folder and replaces `dist/release/` only at the end, so `dist/release/` holds only the signed, merged packages. The single-platform builds stay in `dist/` under their build names (`logos-pukaar_*.lgx`). Do not attach them. `make-index.py` also refuses an unsigned package. Then check the index with `index.py validate --full` from [logos-modules-release-tool](https://github.com/logos-co/logos-modules-release-tool).

</details>

### Which file do I download?

Each Pukaar module is one file that works on every supported computer. Download `pukaar-core.lgx` and `pukaar-ui.lgx` once. Basecamp picks the right build for your computer when it installs them.

| Your computer | Supported |
|---|---|
| Mac with Apple silicon (M1 or newer) | Yes |
| Linux on Intel or AMD (64-bit) | Yes |
| Linux on ARM (64-bit) | Yes |
| Mac with an Intel chip | No |
| Windows | No |

On a computer that is not supported, Basecamp downloads the file but does not install it. It shows an error such as `Package does not contain variant for platform: darwin-x86_64`.
