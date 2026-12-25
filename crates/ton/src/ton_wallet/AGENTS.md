# Software wallets

Use `ton::ton_wallet::TonWallet` for software signing. Ledger signing belongs
in `ton_ledger`. This guide also covers `src/ton_wallet.rs`.

## Construct and sign

- Use `TonWallet::new` for a key pair, `new_with_creds` for mnemonic credentials,
  or `new_with_params` for an explicit workchain and wallet ID. V5R1 has its own
  default ID. Never log mnemonic words, passwords or key bytes. Callers own
  any copies they retain.
- `create_ext_in_msg(int_msgs, seqno, expire_at, add_state_init)` combines body
  construction, signing and wrapping. The lower-level `create_ext_in_body`
  takes **expiry before seqno**. Both are `u32`, so swapping them compiles.
- Preserve the unsigned body hash and version-specific signature placement.
  V5R1 appends the signature. V2, V3 and V4 prepend it. Check the actual
  dispatch in `src/ton_wallet/wallet_version.rs` for supported operations.

## Decode signed V5R1 bodies

Use `WalletV5IntMsgBody::read_signed(&mut cell.parser())` for a relayed request
and `WalletV5ExtMsgBody::read_signed` for an external one. These consume the
complete body and return the request and signature without authenticating it.
Plain `TLB::read` leaves the signature unread.

Keep the prefixes distinct and share strict `InnerRequest` parsing. Preserve
send order and modes. Reject more than 255 sends, extension actions, malformed
lists, truncated signatures and trailing bits or references.

## Extend and verify

Add a `WalletVersion` only when one immutable version describes code, initial
data, address derivation and signing. Update code resources, data and message
types, version dispatch, documentation and package contents together. Verify
address derivation and signed BOCs against deterministic independent vectors.
Run `cargo test -p ton --lib ton_wallet` or narrow to
`cargo test -p ton --lib wallet_v5` for V5R1 codecs.
