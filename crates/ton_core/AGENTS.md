# `ton_core` · cells, codecs and provider traits

Keep this crate independent of network clients, Tokio and native tonlib.
Use checked builders and propagate `TonCoreError`. Put client implementations,
contract schemas and dictionary adapters in `ton`.

## Reading and writing TL-B

Import both `ton_core::TLB` (derive) and `ton_core::traits::tlb::TLB` (trait).
Use `read`/`write`, `from_cell`/`to_cell` or the BOC helpers. Calling
`read_definition` or `write_definition` directly bypasses prefix handling.
See the resolved `ton_macros` guide for derive options.

### Choose the address wire format explicitly

All address adapters are in `ton_core::types::tlb_core::adapters` and can be used
either with `#[tlb(adapter = "...")]` or directly via `.read()`/`.write()`.

| Schema requirement | Rust field / codec | Behavior |
| --- | --- | --- |
| Required standard internal address | `TonAddress` with `InternalAddress` | Always `addr_std`, including internal `0:0`. Rejects null, external, variable and anycast input. Checks int8 workchain on write. |
| Tolk `address?` | `Option<TonAddress>` with `NullableAddress` | `None` is `addr_none`. Present values follow `InternalAddress`, preserving internal zero without a Maybe bit. |
| Default convention | Plain `TonAddress` | Zero serializes as `addr_none`. |
| TL-B `Maybe X` | Plain `Option<T>` | Adds a presence bit before `T`. This changes the layout compared with Tolk `address?`. |
| Preserve raw variants | `types::tlb_core::{MsgAddress, MsgAddressInt, MsgAddressExt}` | Choose the wire record for the variants the schema allows. |

See `src/types/tlb_core/adapters/{internal_address,nullable_address}.rs` and
`src/tests/test_{internal_address,nullable_address}.rs` for implementation and
wire fixtures. Adapters consume only their field. The enclosing record owns
complete-consumption checks.

### Derive before implementing a codec manually

This whole-cell example uses an illustrative opcode.

```rust
use ton_core::TLB;
use ton_core::traits::tlb::TLB;
use ton_core::types::TonAddress;
use ton_core::types::tlb_core::adapters::{ConstLen, InternalAddress, NullableAddress};

#[derive(Debug, PartialEq, TLB)]
#[tlb(prefix = 0xa1, bits_len = 8, ensure_empty = true)]
struct RoutingRecord {
    #[tlb(bits_len = 5)]
    flags: u8,
    #[tlb(adapter = "InternalAddress")]
    recipient: TonAddress,
    #[tlb(adapter = "NullableAddress")]
    response_address: Option<TonAddress>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let record = RoutingRecord {
        flags: 3,
        recipient: TonAddress::ZERO,
        response_address: None,
    };
    let cell = record.to_cell()?;
    assert_eq!(cell.data_len_bits(), 8 + 5 + 267 + 2);
    assert_eq!(RoutingRecord::from_cell(&cell)?, record);
    Ok(())
}
```

Field `bits_len` expands to `ConstLen::<FieldType>::new(n)`, so keep `ConstLen`
in scope. Header `bits_len` specifies the **prefix** width.
`ensure_empty` defaults to false and currently applies to derived structs only.
It rejects remaining bits and references in the current parser. Reserve it for
whole-cell records. Referenced cells need separate validation. For other
types, call `T::read(&mut parser)?` followed by `parser.ensure_empty()?`.

### Other codecs and helpers to reuse

Look in `ton_core::types::tlb_core` for wire types and `ton_core::cell` for cells.

| Wire need | Existing type | Important distinction |
| --- | --- | --- |
| `^T` | `TLBRef<T>` | Stores a reference when embedded as a field. Its own `to_cell()` returns the inner cell directly. Child parsing follows `T`'s strictness. |
| `Either L R` | `TLBEither<L, R>` | Writes a selector bit and the chosen inline value. |
| `Either T ^T` | `TLBEitherRef<T>` | `new` chooses layout from available space. `new_ref` forces a reference. `new_with_layout` controls layout explicitly. Layout affects hashes. |
| Length-prefixed integer/bytes | `VarLenBits<T, N>`, `VarLenBytes<T, N>` | `N` is the width of the length prefix. The constructor's payload length is always in bits, including for `VarLenBytes`, which requires byte alignment. |
| TON coin wire amount | `TLBCoins` | VarUInteger-16 encoding. Use integer base units (nanotons for TON). `types::Coins` adds checked arithmetic. |
| Unary length | `adapters::UnaryLen` | Encodes length as a unary value. |
| Opaque remaining payload | `cell::TonCell` | As an inline TLB field it consumes all remaining bits and refs. Put it last. Use `TLBRef<TonCell>` for a separate child. |

Use `TonCell::builder()`, `CellParser`, `TonCell::slice(CellBorders)`, and
`BoC::from_bytes` for lower-level cell and BOC operations.

Enable `serde` for JSON. By default `TonHash` serializes as hex and `TonAddress`
as URL-safe base64 with that feature. See `src/serde.rs` for
`#[serde(with = "...")]` adapters, including optional values and transaction IDs.
JSON settings do not affect TL-B encoding.

## Implementing providers

Both traits require `Send + Sync + 'static`. See `src/traits/state_provider.rs`
and `src/traits/emulation_provider.rs`.

- `StateProvider::load_state(address, Some(id))` must return that address and
  exact `last_tx_id`. Use `ContractState::new` and its setters to build snapshots.
- `load_state_at(address, before_lt, mc_seqno)` selects the last transaction
  with LT **below** the bound and inclusion height **at or below** the bound.
  Return its post-state with its actual inclusion height. If the selection
  cannot be established, return an error. The default reports unsupported.
  A provisional latest result could be cached as historical state.
- `load_latest_tx_per_address(n)` provides the repeatable delta from `n - 1` to
  `n` for nonzero `n`, at most once per address. `cache_stats()` defaults to
  an empty map. Decorators can forward the underlying counters.
- `EmulationProvider` applies the timeout to the whole operation. Override
  `requires_resolved_state()` to return true if the caller must supply
  `EmulatorContractState::Custom`. Document support for `unix_time` and
  `config_mc_seqno` separately. Preserve provider defaults when absent.

## Checks

Run `cargo test -p ton_core` and add `cargo test -p ton_core --features serde`
for JSON or snapshot changes. Check provider integration with
`cargo test -p ton --lib contracts::contract_client` in the workspace.
For layout-sensitive tests compare bytes, reference positions or cell hashes.
`TLBEitherRef` equality compares only the wrapped value.
