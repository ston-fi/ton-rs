# `ton_macros` · derives and get methods

| Task | Macro | Direct dependency |
| --- | --- | --- |
| Read and write TL-B records | `#[derive(TLB)]` | `ton_core` or `ton` |
| Decode a typed get-method result | `#[derive(FromTVMStack)]` | `ton` |
| Generate get-method bodies | `#[ton_methods]` | `ton`, plus `async-trait` for the recipe below |

Import derives and attributes through `ton_core` or `ton::ton_core`. Import the
traits separately for method calls, e.g. `ton_core::traits::tlb::TLB`.
The TLB expansion looks for a direct `ton_core` first, then `ton`'s re-export.
Check for incompatible versions if types appear identical but trait bounds fail.
Generated paths support renamed dependencies. Adapter expressions use caller scope.

## `#[derive(TLB)]`

| Placement | Attribute | Meaning |
| --- | --- | --- |
| Struct or enum | `#[tlb(prefix = 0xa1, bits_len = 8)]` | Sets the prefix value and width. Both accept expressions and default to zero. |
| Struct field | `#[tlb(bits_len = 24)]` | Fixed-width value, an alias for `ConstLen::<FieldType>::new(24)`. Import `ton_core::types::tlb_core::adapters::ConstLen`. Use a literal here or an adapter for a computed width. |
| Struct field | `#[tlb(adapter = "InternalAddress")]` | Use the adapter's `read`/`write` methods. Import the adapter or put its full path in the string. Expressions such as `ConstLen::<u32>::new(WIDTH)` are supported. |
| Struct | `#[tlb(ensure_empty = true)]` | After reading fields, reject leftover bits **and references in the current cell**. Default is false. Works for named, tuple, and unit structs. |

Choose one of `bits_len` and `adapter` per field. When both are present,
`bits_len` takes precedence. `ConstLen` supports fixed-size Rust integers,
selected fastnum types, big integers, `Vec<u8>` and their optional forms.
For `Option<T>`, the width applies to the present value after a Maybe bit.

Choose strictness at the cell boundary. A strict struct embedded inline before
more fields rejects those fields as leftovers. An outer `ensure_empty` check
does not inspect tails inside referenced cells. Validate those separately.
`TLB::from_cell` and `from_boc*` do not add strictness themselves.
**The enum derive currently does not apply `ensure_empty`**, even if specified.
For a strict enum boundary, read the enum with `TLB::read` and then call
`parser.ensure_empty()`, or wrap it in a strict whole-cell struct.

Enums require exactly one unnamed payload per variant and dispatch on payload
TLB prefixes. An enum's own prefix is additional. Use distinct, unambiguous
payload prefixes. Zero-length prefixes can shadow later variants in fallback
declaration order. The derive also supplies `From<Payload>`, `as_<variant>()`,
`as_<variant>_mut()` and `into_<variant>()` helpers (snake_case variant names).

See `src/tlb_derive.rs` for attributes, `src/tlb_derive_struct.rs` for adapters
and `src/tlb_derive_enum.rs` for dispatch. The `ton_core` guide shows address
and fixed-width fields. Its `src/tests/traits/tlb/test_tlb_enum.rs` covers
enum behavior. Dictionary adapters live in `ton::tlb_adapters`.

## `#[derive(FromTVMStack)]`

Use a named-field struct in the getter's logical result order. The derive reads
fields in reverse because `TVMStack` pops from the end.

- `#[from_tvm_stack(ensure_empty = true)]` rejects remaining stack values after
  extraction. Use for a complete result with a known shape.
- `#[from_tvm_stack(allow_extra = true)]` first discards top values until the
  stack length equals the number of struct fields. Use only for a deliberately
  compatible result shape. It assumes one stack item per field. It can be
  combined with `ensure_empty`, but discarded values are then not rejected.
- Field `#[from_tvm_stack(adapter = InternalAddress)]` consumes one Cell/Slice
  and calls the TLB adapter's `read(&mut CellParser)`. Import the adapter or use
  a fully qualified expression. Quoted expressions are also accepted, matching
  TLB syntax. `NullableAddress` maps encoded addr_none to None and preserves
  `Some` with internal zero. Both adapters reject TVM NULL. Ordinary cell tails
  follow the chosen TLB adapter's policy. This is only for fields encoded inside
  a Cell/Slice. Unannotated fields retain native stack conversion. For TVM NULL
  slots or arbitrary nested tuples, keep their actual stack semantics explicit.
- Both flags default to false. Do not treat `allow_extra` as validation or use
  it to hide a mismatched ABI.

```rust
use ton::block_tlb::{FromTVMStack, TVMStack};
use ton::ton_core::FromTVMStack;

#[derive(Debug, PartialEq, FromTVMStack)]
#[from_tvm_stack(ensure_empty = true)]
struct Counters {
    sent: u32,
    received: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stack = TVMStack::default();
    stack.push_tiny_int(7);
    stack.push_tiny_int(9);
    assert_eq!(Counters::from_stack(&mut stack)?, Counters { sent: 7, received: 9 });
    Ok(())
}
```

See `src/from_tvm_stack_derive.rs` and the `ton` package's
`src/block_tlb/tvm_types/from_tvm_stack.rs` for supported field conversions.

## `#[ton_methods]` and `ton_contract!`

`ton_methods` generates bodyless async get methods in a trait or impl, packs
arguments with `ton::block_tlb::ToTVMStack`, and decodes the return value with
`FromTVMStack`. Default method names are unchanged. Use
`#[ton_methods(name_format = "camelCase")]` for a shared naming convention and
`#[ton_method(name = "getUIVariables")]` for an exact per-method override (which
wins over the format). Use `#[ton_method(id = 109505)]` for an explicit numeric
selector without hashing a name. The ID is an i32 integer literal (decimal or hex,
optionally negative). It bypasses `name_format`. Use exactly one of `name` or
`id` per override, on a bodyless method.

`ton::ton_contract!` is a separate declarative macro owned by `ton`. It supplies
wrapper state and the `TonContract` implementation.

```rust
use ton::contracts::TonContract;
use ton::errors::TonResult;
use ton::ton_contract;
use ton::ton_core::ton_methods;

#[async_trait::async_trait]
#[ton_methods(name_format = "camelCase")]
pub trait CounterMethods: TonContract {
    async fn get_counter(&self) -> TonResult<u32>;
}

ton_contract!(CounterContract: CounterMethods);
```

For typed storage use `ton_contract!(CounterContract<Storage>: CounterMethods)`
with `Storage: TLB`. The default is `TonCell`. Import `TonContract` to call its
`new`, `load_state`, and `load_parsed_data` methods. See `README.md`,
`src/ton_methods.rs`, and `ton`'s `src/contracts/ton_contract.rs` for more recipes.

## Maintaining macros

Use `src/attributes.rs` for derive options. Preserve `key = value`, `key(value)`,
bare flags, duplicate detection across attributes and existing diagnostics.
Keep tolerance such as `allow_extra` opt-in. Test invalid syntax and expansion
in `src/tests/`. If path resolution changes, compile a consumer with renamed
dependencies.

Run `cargo test -p ton_macros` for macro logic. Validate the generated code
in its consumers too. Use `cargo test -p ton_core` for TL-B and
`cargo test -p ton --lib` for stack and method changes. See
`src/tests/test_stack_conversions.rs` and `src/tests/test_ton_methods.rs`
in the `ton` crate for behavior fixtures.
