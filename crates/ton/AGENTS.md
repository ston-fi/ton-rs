# `ton` · messages, contracts, clients and wallets

Use `ton::ton_core` for core types and derives when depending only on `ton`.
The `ton` manifest enables `ton_core/serde` even without native features.
See the resolved `ton_core` and `ton_macros` guides for field codecs, derive
attributes and typed get methods. Keep public paths module-qualified.

| Need | Entry point | Required feature |
| --- | --- | --- |
| Messages, transactions, state init, TVM stacks | `block_tlb` | None |
| Dictionaries and shard trees | `tlb_adapters` | None |
| TEP wrappers, metadata, custom providers, TVM programs | `contracts`, `tvm_methods` | None |
| Software wallets and V5R1 signed bodies | [ton_wallet](src/ton_wallet/AGENTS.md) | None |
| ADNL lite client | `lite_client` | `lite-client` |
| Native tonlib clients and emulators | `tl_client`, `emulators` | `tonlibjson` (includes `lite-client`) |

## Contracts and emulation

- Check `src/contracts/tep/` for Jetton, NFT, SBT and wallet schemas first.
  Use paths such as `contracts::tep::jetton::jetton_master_contract::JettonMasterContract`.
  Use `contracts::tep::snake_data::SnakeData` for byte-aligned snakes. For IPFS,
  configure `contracts::tep::metadata::meta_loader::MetaLoader` via
  `MetaLoader::builder().with_ipfs_base_url(...)` for a dedicated gateway.
  Semi-chain metadata can fall back to on-chain fields. Use
  `with_semichain_external_metadata_required(true)` to require the external document.
- Use `#[ton_methods]` with `ton_contract!(Name<Storage>: Methods)` for typed
  getters. `TonContract::new` is synchronous and lazy. `load_state` and
  `load_parsed_data` retain state for subsequent emulation.
- Build with `ContractClient::builder(state_provider, emulation_provider)?.build()?`.
  Use `ContractClient::emulate_get_method` for raw execution against an address
  or supplied snapshot. Preserve typed errors, VM exit codes and diagnostics.
  For `tvm_methods::calculate_forward_fee`, exclude the root cell and its bits
  from counts. The result is the total before the action-fee split.
- Keep TEP-89 discovery requests in their Jetton modules outside the wallet
  message enum. Preserve raw nullable addresses and the optional owner reference.
  `JettonTakeWalletAddressMsg::from_cell_strict` checks root and owner tails
  locally. Callers must authenticate the sender and correlate the query ID.

### State selection and getter time

`with_state_cursor` and `with_unix_time` each return a clone that shares providers
and preserves the other setting. Reset with `StateCursor::Latest` and
`with_unix_time(None)`.

| Request | State selection | Default configuration height |
| --- | --- | --- |
| Implicit, latest | Resolve via the client if `requires_resolved_state()`, otherwise the executor can resolve the getter address | Provider's choice |
| Implicit, `StateCursor::Historical { before_lt, mc_seqno }` | `load_state_at` with `lt < before_lt` and `inclusion_height <= mc_seqno` | Cursor `mc_seqno`, even after a lazy wrapper loads state |
| Explicit transaction ID or supplied snapshot | Keep that exact state | Provider's choice |

Preserve the transaction's inclusion height on the snapshot. Explicit request
`config_mc_seqno` and `unix_time` override defaults. Propagate unsupported reads
and failures. `TLStateProvider` inherits the unsupported `load_state_at` default.
`TLEmulationProvider` honors `unix_time` but uses its own cached configuration.
Historical replay needs providers that support the requested context.

### Caches and provider replacement

- The builder installs `CachedStateProvider`. Capacity zero disables caching.
  Call `with_default_caches()` before `build()` to enable it. Build inside
  Tokio when enabled, since cache refresh spawns a task. Dropping the client
  can leave an in-flight provider call running.
- Validate identity and bounds before insertion. Apply TTL only to live state
  and latest transaction IDs. Limit exact and historical entries by capacity.
  Coalesce concurrent historical loads and leave failures retryable. Charge
  misses to the cache being filled even when refresh supplies an exact ID.
- Use `client.state_provider()` as a decorator's fallback. Installing an
  `Arc<dyn StateProvider>` via `with_state_provider` adds no cache or task.
  The active provider controls reads and statistics. `with_emulation_provider`
  replaces only the executor. Native library caches belong to
  `emulators::tl_emulation_provider::TLEmulationProvider`. Keep application
  selection rules, getter result caches, tree evidence and instance pooling in callers.

## TVM stack conversions

Declare result fields in logical order. `TVMStack` pops from the end and
reverses serialized order on read. See `src/block_tlb/tvm_types/`.

- `ToTVMStack` accepts native integers without first narrowing to i64.
  For internal addresses, `MsgAddressInt` preserves variable, anycast and
  internal zero forms as a Slice. Plain `TonAddress` encodes zero as `addr_none`.
- `FromTVMStack` for `MsgAddressInt` rejects TVM NULL, external addresses and
  `addr_none`. For a standard internal address encoded in a Cell or Slice,
  use `#[from_tvm_stack(adapter = InternalAddress)]` on a derived field.
- `TLBRef<TonCell>` wraps one Cell or CellSlice directly. `Option<T>` handles
  TVM NULL. Arbitrary `TLBRef<T>` records need their own conversion.

## Dictionaries

Use `std::collections::HashMap` with `#[tlb(adapter = "...")]`. Import adapters
from `ton::tlb_adapters`. See `src/tlb_adapters/dict/` for implementations.
Choose by schema, even when the current map is nonempty.

- `TLBHashMapE` writes a presence bit and a reference for a nonempty dictionary.
  An empty map writes just a zero bit. `TLBHashMap` writes an inline dictionary
  without a presence bit and rejects empty maps.
- Match key encoding and width. `DictKeyAdapterInt<KEY_BITS_LEN, T>` requires
  the same width in the constructor. Also check `DictKeyAdapterUint<T>`,
  `DictKeyAdapterTonHash`, `DictKeyAdapterString`, `DictKeyAdapterMsgAddress`
  and `DictKeyAdapterTonAddress`. Address keys have their own wire conventions.
- Use `DictValAdapterTLB<T>` for `T: TLB` (including `TLBRef<T>` for `^T`) or
  `DictValAdapterNum<T, BITS_LEN>` for fixed-width numbers.
- Extend `DictKeyAdapter` or `DictValAdapter` only for missing encodings.
  Reuse tree and label handling. Shard binary trees use `BinTree<VA>`.

```rust
use std::collections::HashMap;
use ton::tlb_adapters::{DictKeyAdapterInt, DictValAdapterNum, TLBHashMapE};
use ton::ton_core::TLB;
use ton::ton_core::traits::tlb::TLB;

#[derive(Debug, PartialEq, TLB)]
#[tlb(ensure_empty = true)]
struct Counters {
    #[tlb(adapter = "TLBHashMapE::<DictKeyAdapterInt<24, i32>, DictValAdapterNum<u64, 64>>::new(24)")]
    by_index: HashMap<i32, u64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let counters = Counters { by_index: HashMap::from([(-1, 7), (2, 9)]) };
    assert_eq!(Counters::from_cell(&counters.to_cell()?)?, counters);
    Ok(())
}
```

See `src/block_tlb/state_init.rs` and `src/tests/test_dictionary.rs`. Reject
out-of-range signed keys before two's complement conversion. Bound each label
by the remaining width, including inside forks. Accept valid short, long and
same labels, including zero-length labels. Return typed errors for invalid keys
and labels.

## Checks

Start with `cargo test -p ton --lib`. For focused work append a filter such as
`contracts::contract_client`, `test_dictionary` or `tvm_methods`. Add
`--features lite-client` or `--features tonlibjson` for the relevant gated code.
Use `cargo test -p ton --doc` for Rustdoc examples. The separate `--test init`
target includes network tests.

From the workspace, compile native examples with
`cargo check -p examples --examples --features tonlibjson`. Without that feature,
`ton_transfer` and `ton_emulate_get_method` skip their native implementations.
