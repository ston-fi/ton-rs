# ton-rs

Public Rust libraries for TON. Read the guide for each affected crate before
editing. Child guides add local rules. Paths in them start at the crate root.
For wallet work, read both the `ton` and wallet guides, including when editing
`crates/ton/src/ton_wallet.rs` outside the wallet subdirectory.

## Where to start

| Task | Guide | Reuse first |
| --- | --- | --- |
| Cells, BOCs, address formats, amounts, JSON, provider traits | [ton_core](crates/ton_core/AGENTS.md) | `InternalAddress`, `NullableAddress`, `TLBRef`, `TLBEitherRef`, `TLBCoins`, `StateProvider`, `EmulationProvider` |
| Prefixes, field widths, adapters, strict parsing, typed getters | [ton_macros](crates/ton_macros/AGENTS.md) | `TLB`, `FromTVMStack`, `#[ton_methods]` |
| Block and TEP schemas, dictionaries, contracts, networking, emulation | [ton](crates/ton/AGENTS.md) | `block_tlb`, `contracts::tep`, `TLBHashMapE`, `ton_contract!`, `ContractClient`, `tvm_methods` |
| Software wallets and signed requests | [ton_wallet](crates/ton/src/ton_wallet/AGENTS.md) | `TonWallet`, version-specific body codecs |
| Hardware signing, exclusive USB/BLE sessions | [ton_ledger](crates/ton_ledger/AGENTS.md) | `TonLedgerWallet::builder`, `transports::Transport` |

[Examples](examples/Cargo.toml) and [benchmarks](benchmarks/Cargo.toml) are
private consumers. Match example filenames and Cargo targets, using the
demonstrated crate's prefix, e.g. `ton_core_` or `tonlib_core_`.

## Using ton-rs in another project

Run `cargo metadata --format-version 1` in the consumer with its actual features.
Use the consumer's lockfile and follow the resolved graph to the matching
`manifest_path` if multiple versions exist. Read `AGENTS.md` beside the resolved
`ton_core`, `ton_macros` and applicable `ton` or `ton_ledger` manifests. Verify the
API in that source. Older releases may lack guides.
See the [README](README.md) for a reusable downstream instruction.

Compare the schema, layout and error behavior before adding a custom codec,
wrapper or signer. Explain any missing capability. Run the consumer's checks
and wire fixtures. The remaining instructions apply to maintaining ton-rs.

## Changing the libraries

- Use `rust-library-review` for public API, dependency, feature, serialization,
  documentation and release changes, and for all non-trivial changes to
  `ton` or `ton_core`. Review affected guides, README, Rustdoc,
  examples, tests, package includes and changelog. Document behavioral limits,
  errors, panics, ownership, runtime requirements and feature gates where relevant.
- Preserve existing public paths, trait implementations, serialized names and
  construction patterns. Avoid parallel constructors and convenience re-exports.
  Return typed errors for invalid input. Keep features additive and declare
  dependencies in the package using them.
- Use `#[non_exhaustive]` for new extensible enums, errors and returned records.
  Provide a supported construction path for non-exhaustive structs. Applying
  this attribute to an existing exhaustive type can break downstream code.
  Keep caller-constructed fixed wire records exhaustive and document why.
- Preserve the 1023-bit and four-reference limits per cell, TL-B prefixes, field
  order, reference placement and signature layout. Check against known bytes
  or hashes and malformed inputs. Matching round trips alone can hide a shared
  encoder/decoder mistake.
- Mirror source paths under `src/tests/` with `test_*.rs` files. Attach tests
  from the owning module with `#[cfg(test)]` and `#[path = "..."]`, preserving
  feature gates and private access. Use crate-level `tests/` for integration
  tests and fixtures.

## Validation from the workspace root

Choose focused debug checks from the affected guides. For guidance-only changes,
verify links and commands and run `git diff --check`. For packaged guides, check
`cargo package --list --allow-dirty -p <crate>` before commit. For Rust changes,
run `cargo +nightly fmt --check`. See [build CI](.github/workflows/build.yml)
for the pinned formatter, system packages and feature set that skips native tonlib.

**Keep live operations separate.** Unfiltered `cargo test` can run network
integrations in `crates/ton/tests/`. Run those only when requested or required
by current chain behavior. Compile examples with `cargo check`. Never use a
funded transfer as a smoke test. Signing or broadcasting a live transfer
requires explicit authorization.

For the full library matrix including native `tonlibjson`, use these CI targets.
Check changed features in isolation too, since workspace dependencies can
enable additional features.

```sh
cargo test --workspace --lib --all-features
cargo test --workspace --doc --all-features
cargo check --workspace --examples --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo hack check --rust-version --workspace --all-targets --all-features --ignore-private
```

Use [MSRV CI](.github/workflows/msrv.yml) and the workspace `rust-version` for
toolchain checks. For public surface changes, run
`cargo semver-checks -p <crate> --baseline-rev <tag>` against the latest
matching `<crate>-v*` release. Inspect `cargo package --list -p <crate>` for
guides, fixtures and resources. Before publication, verify the build with
`cargo publish --dry-run -p <crate>` from a clean checkout. Release-plz manages
versions and changelogs via [.release-plz.toml](.release-plz.toml) and the
[release workflow](.github/workflows/release.yml).
