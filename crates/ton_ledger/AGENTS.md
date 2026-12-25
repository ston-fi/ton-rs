# `ton_ledger` · Ledger sessions and verified signing

Read the [README](README.md) for platform setup, signing limits and recovery.
The wallet owns an exclusive device session. Callers supply chain state, expiry,
broadcasting and inclusion checks. Never run a funded example without explicit
live-transfer authorization.

## Build a session

Use `ton_ledger::ton_ledger_wallet::TonLedgerWallet::builder(version)` with
`ton::ton_wallet::WalletVersion::V3R2` or `V4R2`. Call `build().await` inside
Tokio with the time driver enabled. Configuration is validated before discovery.

| Feature selection | Transport |
| --- | --- |
| Default `hid` | Selects exactly one USB device unless a transport is supplied |
| `ble` | Discover and connect explicitly, then pass the connection to `with_transport` |
| Without `hid` | Supply `with_transport` or expect `MissingTransport`, even with BLE enabled |

`transports::Transport` is the extension point. Exchange complete short APDUs
within one timeout budget and return both response status bytes. Keep futures
`Send` and enforce exclusive access for the entire session. Use typed errors
from `error`. Keep the public root limited to `ton_ledger_wallet`, `transports`
and `error`. Keep framing private to `transports` and protocol details private
to `protocol`. Document all public items, including generated setters.

## Signing invariants

- Accept TON app 2.x and reject other majors. The source-validated baseline
  is 2.9.1. See [fixture provenance](tests/fixtures/README.md) for pinned sources.
  Version acceptance alone gives no evidence of testing a particular device.
- Accept one internal message as a `TonCell`. Check the count independently
  for caller-built bodies. Preserve exact layout, reject extra currencies and
  verify the device hash and Ed25519 signature locally. Compare private wallet
  assembly with `TonWallet` vectors.
- Keep `SigningPolicy::ClearOnly` as the default. Never silently enable
  `AllowOpaque`, infer token identities or assume nested payloads are clear.
  Validate exact cells before encoding display hints.
- Under `src/protocol/payload/`, use `LedgerSupportedMsg` in `supported_msg.rs`
  for TL-B prefix dispatch and `impl_ledger_hint!` in `hints.rs` for ordered
  mappings over existing TON types. Hint IDs differ from opcodes. Keep
  primitive checks and policy in `encoding.rs`, and comment, DNS and vesting
  rules on typed messages. Preserve standard internal zero in the NFT adapter.
- Wire or signing changes need independent vectors. Keep proof and data
  transcript tests covering request bytes, signature preimages and rejection
  of dirty sessions alongside the codec fixtures.

## Cancellation and transport ownership

- In `src/protocol/client.rs`, keep the session dirty across all chunks and
  after interrupted or uncertain I/O. Never automatically retry, reconnect or
  switch transports. Drop the wallet, resolve any outstanding device prompt
  and build a new session. Host cancellation cannot dismiss the prompt.
- Acquire a process-local lease before spawning a connection worker. Use
  the private OS path (`CString`) for HID and the backend peripheral ID for BLE.
  Display IDs are editable or lossy. Return `TransportError::DeviceBusy` for
  duplicates. The worker retains ownership through failed or cancelled setup,
  blocking calls and resource cleanup.
- In `src/transports/hid.rs`, keep every `HidApi::new()` and enumeration on
  the process-lifetime HIDAPI thread. The macOS manager retains its run loop.
  Refresh discovery per request and skip cancelled queued work. Timeouts
  cannot interrupt native enumeration. Session workers own open, I/O and close.
- In `src/transports/ble.rs`, require confirmed disconnect for lease reuse once
  backend operations begin. Quarantine the ID until process restart if cleanup
  fails, times out or is cancelled. A disconnected-state snapshot is insufficient.
  Keep cleanup bounded and test each outcome.
- BLE discovery allows two seconds beyond its budget to stop scanning. For
  negotiation, check tag `0x08` and size at offset 5. SDKs vary intervening
  bytes. Ignore unrelated notifications within the connection deadline and
  reject truncated or undersized size replies.

## Checks from the workspace

Choose the affected feature sets. Use all four for release validation.

```sh
cargo test -p ton_ledger --no-default-features
cargo test -p ton_ledger
cargo test -p ton_ledger --no-default-features --features ble
cargo test -p ton_ledger --all-features
cargo check -p examples --example ton_ledger_reconnect --features ledger-hid
cargo check -p examples --example ton_ledger_self_transfer --features ledger-ble
```

For release, also apply the workspace release checks and compile a consumer of
the extracted package with each feature set. Check the MSRV, Clippy and Rustdoc.

```sh
cargo hack check --rust-version -p ton_ledger --feature-powerset --all-targets
cargo clippy -p ton_ledger --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc -p ton_ledger --no-deps --all-features
```

Report physical hardware checks separately with model, OS, firmware, app
version, transport, operations and outcome.
