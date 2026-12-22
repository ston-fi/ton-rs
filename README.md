# ton-rs

Set of general-purpose rust libraries to interact with [TON](https://ton.org/) blockchain.

[![CI](https://github.com/ston-fi/ton-rs/actions/workflows/build.yml/badge.svg)](https://github.com/ston-fi/ton-rs/actions/workflows/build.yml)
[![Crates.io](https://img.shields.io/crates/v/ton.svg)](https://crates.io/crates/ton)

This crate is heavily based on the [tonlib-rs](https://github.com/ston-fi/tonlib-rs) repository and also uses [tonlib-sys](https://github.com/ston-fi/tonlib-sys) underneath for the [tonlibjson_client](crates/ton/src/tl_client.rs) implementation.

## ton_macros

- `TLB` Derive macros: Automatically derive TLB trait for your types based on it's members
- Native `Enum` support using TLBPrefix: Automatically match underlying variant by it's prefix (check [ton_core_enum.rs](examples/ton_core_enum.rs) example). Provides powerful enums, but use them carefully; read the [Enum with TLB macros](#enum-with-tlb-macros) chapter.
- `FromTVMStack` field adapters: `#[from_tvm_stack(adapter = InternalAddress)]` decodes a Cell/Slice through an existing TLB adapter; TVM NULL remains a separate representation.
- `#[ton_methods]`: Generate async get-method implementations for contract traits or impl blocks, with optional block-level `name_format` conversion and per-method exact names or numeric selectors.

## ton_core
- `serde` feature: provides few mods to ser/de core types, check [ton_core/src/serde.rs](crates/ton_core/src/serde.rs). Disabled by default.
- [EmulationProvider](crates/ton_core/src/traits/emulation_provider.rs) - Provider-neutral interface used to execute TVM get methods
- [TonCell](crates/ton_core/src/cell/ton_cell.rs)
- [TonAddress](crates/ton_core/src/types/ton_address.rs)
- [`InternalAddress`](crates/ton_core/src/types/tlb_core/adapters/internal_address.rs): use `#[tlb(adapter = "InternalAddress")]` for a required standard internal address, including internal `0:0`. Default `TonAddress` serialization maps zero to `addr_none`. The adapter rejects null, external, variable-length and anycast addresses and checks the int8 workchain range.
- [`NullableAddress`](crates/ton_core/src/types/tlb_core/adapters/nullable_address.rs): use `#[tlb(adapter = "NullableAddress")]` on `Option<TonAddress>` to match Tolk `address?` for nullable standard internal addresses. It writes `addr_none` for `None`, delegates `Some` to `InternalAddress`, and keeps `Some(0:0)` distinct from `None`, without an extra `Maybe` bit.
- [TLB](crates/ton_core/src/traits/tlb.rs) - Trait allows you read/write arbitrary objects in BOC format
- [Types](crates/ton_core/src/types) - Few basic types, common and stable enough to be in core

## ton
- `ton_contract!`: Generate a `TonContract` wrapper type and optionally implement method traits for it.
- `lite-client` feature: Disabled by default. Enable it for the ADNL-based `LiteClient`; it also enables the networking dependencies required by that client.
- `tonlibjson` feature: Disabled by default. Enable it for the native `TLClient`, emulator implementations, `TLStateProvider`, and `ton::emulators::tl_emulation_provider::TLEmulationProvider`. `ContractClient` and `TonContract` can be used without it by supplying custom providers.
  This feature includes `lite-client` because `TLClient` uses it to refresh the network configuration's init block.
- `WalletVersion` and `LiteNodeFilter` serialize using their Rust variant names; `TVMGetMethodID` serializes as an integer or string according to its variant.
- Use `TON_NET_CONF_MAINNET_PATH` or `TON_NET_CONF_TESTNET_PATH` env variables to override `netconfig.json` and use your own TON nodes.
- [TLBAdapters](crates/ton/src/tlb_adapters.rs) - Allows you to work with rust types like HashMap, and still serialize it properly for TON
- [BlockTLB](crates/ton/src/block_tlb.rs) - Bunch of types to interact with raw blockchain data (However it's not fully covered)
- [TonWallet](crates/ton/src/ton_wallet.rs) - Wrapper of wallet to sign and create external messages
- `ton::ton_wallet::WalletV5IntMsgBody::read_signed` decodes relayed V5R1 requests from a cell parser, returning the ordered sends and signature. The wallet verifies the signature.
- [TLClient](crates/ton/src/tl_client.rs) - Using `tonlibjson` to interact with TON network
- [TonContract](crates/ton/src/contracts/ton_contract.rs) - Use it with `ContractClient::builder(state_provider, emulation_provider)` to get data or execute methods on TON contracts
- `ContractClient::emulate_get_method(request)` executes raw get methods against an address or supplied state.
- [tvm_methods](crates/ton/src/tvm_methods.rs) provides typed TVM program wrappers, including `calculate_forward_fee`.
- TEP-89 asynchronous wallet-address requests/replies live in `contracts::tep::jetton::{jetton_provide_wallet_address_msg, jetton_take_wallet_address_msg}`. Raw addresses preserve none versus internal zero; reply authentication and query correlation remain caller-owned. Use `JettonTakeWalletAddressMsg::from_cell_strict` to reject both root and included-owner tails.
- Standard Jetton, NFT, SBT, and TON wallet contract wrappers live under `contracts::tep`, grouped into public modules by standard and implementation. For example, use `contracts::tep::jetton::jetton_master_contract::JettonMasterContract` or `contracts::tep::ton_wallet::TonWalletContract`.
- `contracts::tep::metadata::meta_loader::MetaLoader` resolves `ipfs://` metadata through the IPFS Foundation's best-effort public gateway by default. Production applications should configure their own gateway with `MetaLoader::builder().with_ipfs_base_url(...)`.

`ContractClient::builder(...).with_default_caches()` configures 5,000-entry state caches. The contract TTL applies to live state and latest transaction IDs (five minutes by default). Exact and historical states are evicted by capacity. A capacity of zero disables all state caches. When using the native adapter, configure emulator library caches independently with `ton::emulators::tl_emulation_provider::TLEmulationProvider::with_default_caches()`.
State caches require an active Tokio runtime when the client is built and start a background refresh task. Dropping the client does not cancel an in-flight provider call; refresh retries while the cache is in use.
`TonContract::new()` synchronously stores the contract address and optional transaction ID. `load_state()` and `load_parsed_data()` load and retain state; emulation uses retained state when available. The client resolves address requests when the state cursor selects history or `EmulationProvider::requires_resolved_state()` returns true. Otherwise the emulation provider handles address resolution.

`Mnemonic` clears its owned words and password on drop, and `KeyPair` clears its
secret key bytes. Caller-owned mnemonic strings and copies read from the public
`KeyPair::secret_key` field remain the caller's responsibility.

## Ledger wallets

> [!WARNING]
> **Risk of permanent loss of funds — use at your own risk.**
>
> `ton_ledger` is provided “as is”, without warranties. To the extent permitted
> by applicable law and subject to the Apache-2.0 license, the authors,
> maintainers, and contributors are not responsible for lost funds or other
> damages arising from its use. You are responsible for reviewing and testing
> your integration and every transaction you approve.
>
> **Always test with a small amount you can afford to lose before using larger
> amounts.** Use a dedicated test wallet with a minimal balance, allow for network
> fees, and confirm that the recipient received the funds on-chain before
> proceeding. Repeat these checks after changing your integration, device,
> firmware, or TON app version. A successful test does not guarantee future safety.
>
> Verify the destination, amount, and all available transaction details on the
> Ledger screen before approving. Do not approve blind signing or opaque payloads
> unless you independently understand and verify what they authorize. Hardware
> signing and local signature checks do not guarantee that a transaction is safe
> or that it succeeded on-chain. Confirmed blockchain transfers cannot be undone
> by this library or its maintainers.

[`ton_ledger`](crates/ton_ledger/README.md) provides V3R2/V4R2 signing through
USB HID (default), optional Bluetooth, or an exclusive custom transport.
Signatures and exact-message hashes are checked locally. The library owns no
network provider. Its firmware profile is pinned to TON app 2.9.1; hardware
acceptance remains separate from deterministic tests. A manual
[USB-first self-transfer example](examples/ton_ledger_self_transfer.rs)
shows how to sign and broadcast 0.01 TON to the same deployed mainnet wallet. See the crate README for platform setup and limits.

## Rust version

The minimum supported Rust version (MSRV) is 1.94. CI verifies every published
crate, target, and feature against the declared MSRV and checks weekly whether
the latest dependency releases still support it. MSRV increases are released
as minor compatibility changes.


## Getting started

### Using ton-rs with coding agents

Start with the [agent guide](AGENTS.md)
for built-in adapters, macro flags, dictionaries, and contract helpers. The crate
guides are also shipped in published packages. `CLAUDE.md` imports the shared
root guide for work in this repository.

For work in another project, add this instruction to that project's `AGENTS.md`
or `CLAUDE.md` (dependency guides may not be loaded automatically):

> Before implementing TON serialization or contract integration, locate the
> resolved ton-rs packages with `cargo metadata --format-version 1`. Read
> `AGENTS.md` beside the `ton_core`, `ton_macros`, and relevant `ton`/`ton_ledger`
> manifests. Reuse their adapters, derives, and typed helpers before writing
> custom implementations; check behavior against the resolved version's source.

### Examples

Examples can be found in [examples](examples) folder (feel free to add your own)

- [ton_emulate_get_method](examples/ton_emulate_get_method.rs): network-backed contract emulation; requires `--features tonlibjson`.
- [ton_transfer](examples/ton_transfer.rs): signs and broadcasts a transfer; requires `--features tonlibjson` and deliberate account/recipient configuration.
- [ton_ledger_self_transfer](examples/ton_ledger_self_transfer.rs): USB-first Ledger signing with Bluetooth fallback; requires `--features ledger-ble` and spends mainnet fees.
- [ton_ledger_reconnect](examples/ton_ledger_reconnect.rs): reads addresses before and after USB Ledger replacement in one process; requires `--features ledger-hid`, with no signing or broadcasting.

Run examples through `cargo run -p examples --example <name> --features <features>`.
Compilation is separate from execution; do not run transfer examples as smoke tests.

### Basic usage

Build and read a cell with `ton_core`:

```rust
use ton_core::cell::TonCell;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = TonCell::builder();
    builder.write_bits([1, 2, 3], 24)?;
    let cell = builder.build()?;
    let mut parser = cell.parser();
    assert_eq!(parser.read_bits(24)?, [1, 2, 3]);
    parser.ensure_empty()?;
    Ok(())
}
```

Derive a TLB codec and round-trip a typed record:

```rust
use ton_core::TLB;
use ton_core::traits::tlb::TLB;

#[derive(Debug, PartialEq, TLB)]
#[tlb(prefix = 0xc4, bits_len = 8)]
struct GlobalVersion {
    version: u32,
    capabilities: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let original = GlobalVersion { version: 1, capabilities: 0 };
    let cell = original.to_cell()?;
    assert_eq!(GlobalVersion::from_cell(&cell)?, original);
    Ok(())
}
```

### Enum with TLB macros
TLB macros can derive TLB for enums. You can define enums with a common prefix or with no common prefix.
Enums without a common prefix are tricky: if you embed such an enum into another enum, its variants are effectively inlined into the outer enum.
```rust
use ton_core::TLB;

#[derive(TLB)]
#[tlb(prefix = 0b010, bits_len = 3)]
struct Variant1(u8);

#[derive(TLB)]
#[tlb(prefix = 0b011, bits_len = 3)]
struct Variant2(u8);

#[derive(TLB)]
enum InnerEnum { // No common prefix
    Variant1(Variant1), // Prefix = 0b010
    Variant2(Variant2), // Prefix = 0b011
}

#[derive(TLB)]
#[tlb(prefix = 0b1, bits_len = 1)] // Common prefix 
enum OuterEnum { 
    OuterVariant1(u16), // Prefix overall = 0b101
    OuterVariant2(InnerEnum),
}
```
This is effectively parsed as:
```rust
enum OuterEnum {
    OuterVariant1(u16), // Prefix overall = 0b101
    Variant1(u8),       // Prefix overall = 0b1010
    Variant2(u8),       // Prefix overall = 0b1011
}
```
Be careful with null (zero-length) prefixes. A null prefix acts like a wildcard; during parsing, variants are tried in declaration order, so a null-prefix variant placed earlier can consume the input before later variants are considered. See tests in [ton_core/src/tests/traits/tlb/test_tlb_enum.rs](crates/ton_core/src/tests/traits/tlb/test_tlb_enum.rs) for the shadowing and the safe-prefix example.

## Contribution

Repository and crate-specific guidance lives in [`AGENTS.md`](AGENTS.md).
Public API changes must preserve wire formats, document compatibility impact,
and keep one supported construction path. Open enums and returned records use
`#[non_exhaustive]`; fixed TLB records remain exhaustive when their fields are
the serialization contract.

If you face with some unclear parts or bugs, your can add a new example or improve documentation.

If you implemented some general feature, please make sure it's covered by tests (unit tests if possible)

### Historical state and getter time

Set state selection and fallback TVM time independently on a client clone.
The clone shares the original providers and their caches.

```rust
use ton::contracts::{ContractClient, StateCursor};

fn observe(client: &ContractClient, before_lt: u64, mc_seqno: u32, unix_time: u32) -> ContractClient {
    client
        .with_state_cursor(StateCursor::Historical { before_lt, mc_seqno })
        .with_unix_time(Some(unix_time))
}
```

The cursor bounds implicit reads by transaction LT (exclusive) and masterchain
inclusion height (inclusive). Use `with_state_cursor(StateCursor::Latest)` to restore
live selection. Use `with_unix_time(None)` to restore provider-controlled time.
Implicit historical reads require `StateProvider::load_state_at`. Unsupported reads fail
without falling back to live state. Providers return the selected transaction's
inclusion height and the client preserves it on loaded snapshots. For implicit
historical getters, the client supplies the observation height via
`EmulatorGetMethodRequest::config_mc_seqno`. An explicit request height takes
precedence. Exact transaction IDs and supplied snapshots keep the provider's
usual configuration selection unless the request specifies a height.

The builder wraps the supplied `StateProvider` in a caching provider. Use
`client.state_provider()` as a decorator's fallback to share its caches and refresh
task. `client.with_state_provider(provider)` takes an `Arc<dyn StateProvider>`
and installs it on a clone without creating another cache. `client.cache_stats()` reports the active provider's counters.
Providers default to an empty map. A decorator can forward `cache_stats()`
and delegate reads to the shared provider. Snapshot clones share code and data BOCs.
Use `client.with_state_provider(source.state_provider())` to share an existing
client's provider directly. The default cache reports `state_at_req` for each
historical request, `state_at_miss` for each underlying load attempt, and
`state_at_entry_count` for the approximate number of historical entries.
Concurrent requests for one key share a load. Failed loads count as misses
and leave the key available for retry.
Use `with_emulation_provider` to change the executor independently.

An explicit request time wins. `TLEmulationProvider` honors this time but continues
using its own cached blockchain configuration. Other providers may ignore the time.
State selection alone does not reproduce historical execution. For native reuse,
`TVMEmulator::refresh_c7` updates context while retaining the installed configuration.
Use `set_c7` to change configuration as well.
