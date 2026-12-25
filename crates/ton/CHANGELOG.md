# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.15](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.14...ton-v0.4.15) - 2026-12-25

### Other

- release ([#256](https://github.com/ston-fi/ton-rs/pull/256))
- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

## [0.4.15](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.14...ton-v0.4.15) - 2026-12-25

### Other

- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

## [0.4.14](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.13...ton-v0.4.14) - 2026-12-22

### Added

- *(ton)* support historical state selection and configurable getter time ([#255](https://github.com/ston-fi/ton-rs/pull/255))

### Added

- Encode and decode V5R1 relayed send bodies with `WalletV5IntMsgBody`.
  Use `read_signed` to read the full request and its signature.
- Support scoped historical state selection, composable state providers and a separate
  getter executor on a client clone. Implicit historical getters pass configuration
  height separately from the transaction's inclusion height.
- Select `StateCursor::Latest` or `StateCursor::Historical` with `ContractClient::with_state_cursor`.
  Use `with_unix_time(None)` to restore provider-controlled time independently.
- Report historical requests, load attempts and approximate entry counts in
  `ContractClient::cache_stats()`. The new provider APIs require `ton_core` 0.3.13 or later within 0.3.
- Honor optional getter time in `TLEmulationProvider` and support client fallback time.
- Expose `TVMEmulator::refresh_c7` to update context while keeping the installed configuration.

### Changed

- Apply the contract cache TTL only to live state and latest transaction IDs.
  Exact and historical snapshots are evicted by capacity.

### Fixed

- Read the V5 extension flag even when the send list is absent. Both V5 request
  decoders validate send list links and limits. Signed requests reject trailing data.
- Count live state cache misses as live reads even when a refresh supplies the transaction ID.

## [0.4.13](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.12...ton-v0.4.13) - 2026-11-16

### Added

- *(ton)* expose raw TVM execution and add named program wrappers ([#253](https://github.com/ston-fi/ton-rs/pull/253))

### Added

- Expose `ContractClient::emulate_get_method` for raw address-based and supplied-state get-method execution through the configured provider.
- Add `tvm_methods::calculate_forward_fee`, a typed TVM program wrapper returning total forwarding cost from caller-supplied billable statistics.

## [0.4.12](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.11...ton-v0.4.12) - 2026-10-29

### Other

- support adapters for FromTVMStack ([#249](https://github.com/ston-fi/ton-rs/pull/249))

### Added

- Add native `MsgAddressInt` TVM arguments preserving all internal address forms.

## [0.4.11](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.10...ton-v0.4.11) - 2026-10-28

### Other

- cache native builds and gate releases ([#247](https://github.com/ston-fi/ton-rs/pull/247))
- to_tvm_stack for numerics + numeric method_name ([#246](https://github.com/ston-fi/ton-rs/pull/246))

### Added

- Add native integer TVM arguments and `MsgAddressInt`/`TLBRef<TonCell>` result conversions.

## [0.4.10](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.9...ton-v0.4.10) - 2026-10-27

### Other

- make ton-rs helpers discoverable to agents ([#244](https://github.com/ston-fi/ton-rs/pull/244))

## [0.4.9](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.8...ton-v0.4.9) - 2026-10-23

### Added

- *(ton)* add TEP-89 wallet discovery message codecs ([#242](https://github.com/ston-fi/ton-rs/pull/242))

### Added

- Add TEP-89 wallet-address request/reply codecs with literal nullable addresses and strict included-owner parsing.

## [0.4.8](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.7...ton-v0.4.8) - 2026-10-02

### Other

- Fix #NI: Validate signed dictionary keys and label bounds ([#240](https://github.com/ston-fi/ton-rs/pull/240))

## [0.4.7](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.6...ton-v0.4.7) - 2026-10-02

### Other

- Implement #NI: Add nullable Tolk address adapter ([#238](https://github.com/ston-fi/ton-rs/pull/238))

## [0.4.6](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.5...ton-v0.4.6) - 2026-10-02

### Other

- add InternalAddress TLB adapter ([#236](https://github.com/ston-fi/ton-rs/pull/236))

## [0.4.5](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.4...ton-v0.4.5) - 2026-09-25

### Other

- Fix #231: Keep HIDAPI thread alive across Ledger reconnections ([#232](https://github.com/ston-fi/ton-rs/pull/232))

## [0.4.3](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.2...ton-v0.4.3) - 2026-09-23

### Other

- fix renamed example references and document fund risks
- Ton ledger ([#228](https://github.com/ston-fi/ton-rs/pull/228))
- Contract client builder arc ([#227](https://github.com/ston-fi/ton-rs/pull/227))

## [0.4.2](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.1...ton-v0.4.2) - 2026-09-01

### Other

- Implement #NI: Support TonABI-generated contracts ([#225](https://github.com/ston-fi/ton-rs/pull/225))
- update default IPFS gateway ([#224](https://github.com/ston-fi/ton-rs/pull/224))
- Implement #NI: Require semichain external metadata ([#223](https://github.com/ston-fi/ton-rs/pull/223))

### Added

- Added `MetaLoader::builder().with_semichain_external_metadata_required(true)` to return semi-chain external-loading errors instead of falling back to on-chain metadata.
- Added TVM stack conversions for `MsgAddress`, preserving internal, external, and `addr_none` variants.

### Changed

- Changed the default IPFS metadata gateway from the retired Cloudflare public endpoint to `https://ipfs.io/ipfs`.

## [0.4.1](https://github.com/ston-fi/ton-rs/compare/ton-v0.4.0...ton-v0.4.1) - 2026-08-29

### Other

- Ton ni update msrv ci ([#221](https://github.com/ston-fi/ton-rs/pull/221))

### Changed

- **Breaking:** Open public enums, errors, decoded responses, get-method results, wallet types, and snapshots are now `#[non_exhaustive]`; downstream matches need a wildcard and non-exhaustive structs must use their construction APIs.
- **Breaking:** `ContractClient::builder` now requires separate `StateProvider` and `EmulationProvider` implementations. Native tonlib users should pass `TLStateProvider` and `ton::emulators::tl_emulation_provider::TLEmulationProvider`; `TLProvider` has been removed.
- **Breaking:** Replace `ContractClient::Builder::with_emulator_pool(pool)` with `ton::emulators::tl_emulation_provider::TLEmulationProvider::new(client, pool)`, and replace `with_emulator_pool_size` with `EmulatorPool::builder().with_threads_count(...)`.
- **Breaking:** The former `with_libs_cache_*`, `with_libs_not_found_cache_*`, `with_code_libs_cache_*`, and `with_max_dyn_libs_per_contract` settings move to the matching `ton::emulators::tl_emulation_provider::TLEmulationProvider` methods. Call `with_default_caches` on both the contract-client builder and `ton::emulators::tl_emulation_provider::TLEmulationProvider` to retain both cache groups.
- **Breaking:** Removed `mc_seqno` from `TonContract::emulate_get_method`.
- **Breaking:** Moved the TEP tree under `ton::contracts::tep` and replaced its glob re-exports with named public modules. Standard contract wrappers and get-method results now use paths such as `ton::contracts::tep::jetton::jetton_master_contract`; `TonWalletContract` lives in `ton::contracts::tep::ton_wallet`.
- **Breaking:** Renamed `ton_core::traits::state_provider::TonContractState` to `ContractState`.
- **Breaking:** Renamed `TonContract::get_state` to `load_state` and `get_parsed_data` to `load_parsed_data`.
- **Breaking:** `TonContract::new` is now synchronous. State loads lazily for direct access, while emulation delegates unresolved addresses to `EmulationProvider`; `load_state` is now async and fallible. Manual implementations must also implement `get_emulator_contract_state` to return loaded custom state or the unresolved address and transaction ID.
- **Breaking:** `TonContract` now uses `async_trait`; manual implementations must apply `#[async_trait::async_trait]` and implement `load_state` as an `async fn`.
- **Breaking:** Direct contract state loading and get-method emulation on `ContractClient` are now private to the contracts module; consumers should use `TonContract`.
- **Breaking:** `LiteClient`, its error variants, and its transport dependencies now require the `lite-client` feature. The `tonlibjson` feature enables `lite-client` automatically.
- Contract APIs are now available without `tonlibjson`; the feature only supplies native tonlib clients and provider implementations.
- **Breaking:** `TLEmulationProvider` no longer resolves address-based requests itself. `ContractClient` honors its `requires_resolved_state` capability and loads through the configured `StateProvider`; direct callers must supply `EmulatorContractState::Custom`.
- The default get-method emulation timeout is now 10 seconds because it covers provider-owned configuration and library loading in addition to TVM execution.

## [0.3.1](https://github.com/ston-fi/ton-rs/compare/ton-v0.3.0...ton-v0.3.1) - 2026-08-27

### Other

- add serde for public enums ([#217](https://github.com/ston-fi/ton-rs/pull/217))

## [0.3.0](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.6...ton-v0.3.0) - 2026-07-25

### Other

- Refactor #NI: Make hashes and addresses copyable ([#213](https://github.com/ston-fi/ton-rs/pull/213))

## [0.2.6](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.5...ton-v0.2.6) - 2026-07-21

### Other

- Up sys ([#211](https://github.com/ston-fi/ton-rs/pull/211))

## [0.2.5](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.4...ton-v0.2.5) - 2026-06-30

### Other

- return error instead of unwrap

## [0.2.4](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.3...ton-v0.2.4) - 2026-06-20

### Other

- From tvm stack update ([#207](https://github.com/ston-fi/ton-rs/pull/207))

## [0.2.3](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.2...ton-v0.2.3) - 2026-06-19

### Other

- up ton version
- move crates to /crates
- Ton methods naming update ([#202](https://github.com/ston-fi/ton-rs/pull/202))

## [0.2.2](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.1...ton-v0.2.2) - 2026-06-04

### Other

- *(ton)* release v0.2.2 ([#199](https://github.com/ston-fi/ton-rs/pull/199))
- reset connection on error ([#200](https://github.com/ston-fi/ton-rs/pull/200))

## [0.2.2](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.1...ton-v0.2.2) - 2026-06-04

### Other

- reset connection on error ([#200](https://github.com/ston-fi/ton-rs/pull/200))

## [0.2.1](https://github.com/ston-fi/ton-rs/compare/ton-v0.2.0...ton-v0.2.1) - 2026-06-03

### Other

- Up sys 2026.05 ([#198](https://github.com/ston-fi/ton-rs/pull/198))

## [0.1.6](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.5...ton-v0.1.6) - 2026-05-18

### Other

- Complete lite client ([#195](https://github.com/ston-fi/ton-rs/pull/195))

## [0.1.5](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.4...ton-v0.1.5) - 2026-05-11

### Other

- Metacontent parsing fallback ([#193](https://github.com/ston-fi/ton-rs/pull/193))

## [0.1.4](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.3...ton-v0.1.4) - 2026-05-01

### Other

- Complete block tlb ([#189](https://github.com/ston-fi/ton-rs/pull/189))

## [0.1.3](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.2...ton-v0.1.3) - 2026-04-09

### Other

- support lite_api::send_msg ([#185](https://github.com/ston-fi/ton-rs/pull/185))

## [0.1.2](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.1...ton-v0.1.2) - 2026-04-01

### Added

- migration from `nacl` to `ed25519_dalek` ([#182](https://github.com/ston-fi/ton-rs/pull/182))

## [0.1.1](https://github.com/ston-fi/ton-rs/compare/ton-v0.1.0...ton-v0.1.1) - 2026-02-26

### Other

- update Cargo.toml dependencies

## [0.0.18](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.17...ton-v0.0.18) - 2026-01-19

### Other

- cleanup TonWallet interface
- impl FromTVMStack for TVMStack

## [0.0.17](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.16...ton-v0.0.17) - 2026-01-16

### Other

- [SBT] Added sbt methods trait ([#175](https://github.com/ston-fi/ton-rs/pull/175))
- add comments
- add hekper function for TxDescr

## [0.0.16](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.15...ton-v0.0.16) - 2026-01-14

### Other

- cleanup FromTVMStack optional test
- support Option from FromTVMStack ([#173](https://github.com/ston-fi/ton-rs/pull/173))
- BE 3102 ([#171](https://github.com/ston-fi/ton-rs/pull/171))

## [0.0.15](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.14...ton-v0.0.15) - 2026-01-02

### Other

- support FromTVMStack for String

## [0.0.14](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.13...ton-v0.0.14) - 2025-12-30

### Other

- update last_mc_blocks_div_100 ([#168](https://github.com/ston-fi/ton-rs/pull/168))

## [0.0.13](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.12...ton-v0.0.13) - 2025-12-28

### Fixed

- fix TVMTuple TLB ([#166](https://github.com/ston-fi/ton-rs/pull/166))

## [0.0.12](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.11...ton-v0.0.12) - 2025-12-24

### Other

- up emulator_pool interface ([#165](https://github.com/ston-fi/ton-rs/pull/165))
- increase default pool timeout 10ms -> 1s

## [0.0.11](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.10...ton-v0.0.11) - 2025-12-23

### Other

- FromTVMStack, ToTVMStack, #[ton_methods] macro
- meaningful timeout for emulation

## [0.0.10](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.9...ton-v0.0.10) - 2025-12-17

### Fixed

- fix tonlib error parsing

### Other

- ton_contract! macro cares about includes itself + up sys
- tl_provider uses 1 connection to fetch blocks, fix naming in tep templated types, put ContractMethods together with ContractImpl
- ton_contract! supports ContractDataType as template argument
- Add tx emulator test and TxEmulOrdArgs serializator ([#157](https://github.com/ston-fi/ton-rs/pull/157))
- add warn on error receiving
- Single EmulatorPool for Tx & TVM emulators
- Tvm result macros ([#152](https://github.com/ston-fi/ton-rs/pull/152))
- PartialEq for TVMStack ([#153](https://github.com/ston-fi/ton-rs/pull/153))
- Testnet constants ([#150](https://github.com/ston-fi/ton-rs/pull/150))

## [0.0.9](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.8...ton-v0.0.9) - 2025-12-08

### Other

- cleanup & fix ton_cell_num ([#147](https://github.com/ston-fi/ton-rs/pull/147))
- Tvmresult trait extending ([#146](https://github.com/ston-fi/ton-rs/pull/146))
- use fastnum instead of bignum in tvm ([#145](https://github.com/ston-fi/ton-rs/pull/145))
- derive From<Variant> for boxed types
- Support tlb templates ([#125](https://github.com/ston-fi/ton-rs/pull/125))
- don't start recent_tx_loop if contract_cache is disabled ([#143](https://github.com/ston-fi/ton-rs/pull/143))
- add enum example

## [0.0.8](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.7...ton-v0.0.8) - 2025-11-29

### Other

- Dynamic libs loading + emulator pool
- Update rust version ([#141](https://github.com/ston-fi/ton-rs/pull/141))

## [0.0.7](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.6...ton-v0.0.7) - 2025-11-21

### Other

- Be 2795 dynamically configurable pools ([#126](https://github.com/ston-fi/ton-rs/pull/126))

## [0.0.6](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.5...ton-v0.0.6) - 2025-11-20

### Other

- impl From<String> for TonAddress

## [0.0.5](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.4...ton-v0.0.5) - 2025-11-10

### Fixed

- fix typo in readme

### Other

- up badges in readme

## [0.0.4](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.3...ton-v0.0.4) - 2025-10-28

### Fixed

- fix signed dict keys ([#119](https://github.com/ston-fi/ton-rs/pull/119))

## [0.0.3](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.2...ton-v0.0.3) - 2025-10-24

### Other

- support ScaledUI methods, restruct contracts ([#109](https://github.com/ston-fi/ton-rs/pull/109))

## [0.0.2](https://github.com/ston-fi/ton-rs/compare/ton-v0.0.1...ton-v0.0.2) - 2025-10-21

### Fixed

- fix stack pop error msg

### Other

- cleanup tlconnection
- typos fix

## [0.0.39](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.38...ton_lib-v0.0.39) - 2025-08-20

### Fixed

- fix tests without tonlibjson feature
- fix clippy

### Other

- add TVMResult trait
- make build works without tonlibjson feature & speedup build

## [0.0.38](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.37...ton_lib-v0.0.38) - 2025-08-15

### Other

- derive basic traits for few structs
- init meta
- snake_data support
- support Eq for SimpleLib

## [0.0.37](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.36...ton_lib-v0.0.37) - 2025-07-23

### Fixed

- fixed readme, added transaction link to example

### Other

- rewrite contract_client
- Upgraded readme
- Improved example and fixed error display
- up readme
- up default parallel requests

## [0.0.36](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.35...ton_lib-v0.0.36) - 2025-07-07

### Other

- calc hash using queue
- cargo fmt
- up deps
- Revert "upd version and CHANGELOG.md"
- upd version and CHANGELOG.md
- add cache test
- add cache for emulate_get_method

## [0.0.35](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.34...ton_lib-v0.0.35) - 2025-07-01

### Other

- support ShardIdent::merge()
- lazy_load for cell_hash

## [0.0.34](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.33...ton_lib-v0.0.34) - 2025-06-30

### Fixed

- fix rust 1.80 formatting
- fix FutureSplitMerge TLB impl

### Other

- bump sys 2025.6

## [0.0.31](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.30...ton_lib-v0.0.31) - 2025-06-07

### Other

- rename Ordinal -> Ord
- add tx_emulator
- up TonCellUtils interface

## [0.0.30](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.29...ton_lib-v0.0.30) - 2025-06-06

### Other

- cleanup TonHash traits

## [0.0.29](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.28...ton_lib-v0.0.29) - 2025-06-06

### Other

- add _mut getters to MaybeAccount
- :contains_addr
- add test_block_tlb_block_info_prev_block_ids
- :split, prev_block_ids()
- rename workchain -> wc
- add ShardAccount::NON_EXIST
- add test_get_wallet_data_result_from_stack_bigint_balance_int

## [0.0.28](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.27...ton_lib-v0.0.28) - 2025-06-03

### Other

- Fix get wallet data tinyint ([#56](https://github.com/Sild/ton_lib_rs/pull/56))

## [0.0.27](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.26...ton_lib-v0.0.27) - 2025-06-02

### Other

- cleanup TonHash tests
- tx.out_msgs is vec
- add default values for entities
- use proper primitives for VarLenBytes
- const Coins::ZERO
- created_at, created_lt, use u128 for grams
- lazy_load for ConfigParams
- from_slize -> from_slice_sized, as_mut_mut -> as_smth_mut
- support ConfigParams
- use Coins instead of Grams, add to_uint converters
- cleanup tvm_emulator
- client module structure and naming updated ([#52](https://github.com/Sild/ton_lib_rs/pull/52))
- Be 2452 2 ([#51](https://github.com/Sild/ton_lib_rs/pull/51))
- Be 2452 Review/refactor boc module ([#49](https://github.com/Sild/ton_lib_rs/pull/49))

## [0.0.26](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.25...ton_lib-v0.0.26) - 2025-05-26

### Other

- use tlb types in clients, support retry in lite_client
- move tonlibjson serde to tonlibjson mod
- don't do extra copy in boc builder
- move EMPTY_CELL_HASH from TonHash to TonCell

## [0.0.25](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.24...ton_lib-v0.0.25) - 2025-05-24

### Other

- partial support for MCBlockExtra
- add tests for block hash, block_info values
- support retry for tl_client

## [0.0.24](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.23...ton_lib-v0.0.24) - 2025-05-22

### Fixed

- fix CurrencyCollection::other

### Other

- get nice error if from_boc failed
- rename files, add retry config options for tl_client

## [0.0.23](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.22...ton_lib-v0.0.23) - 2025-05-21

### Other

- support storage_extra_info
- rename TLBType -> TLB
- update exports

## [0.0.22](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.21...ton_lib-v0.0.22) - 2025-05-21

### Fixed

- fix TLB ComputeSkipReasonNoState

### Other

- hide println
- reduce default max_parallel_requests 1000 -> 200
- up ton_net_conf interface

## [0.0.21](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.20...ton_lib-v0.0.21) - 2025-05-21

### Fixed

- fix write_num in builder, fix bits_len in Coins
- fix prunned_branch serialization

### Other

- Merge pull request #34 from Sild/dev
- hide useless wornings
- TLBDerive for enum produces as_X, as_mut_X, is_X, From<variant> impls
- replace entities
- TLClient can clone, to_boc doesn't write crc32 by default
- add tests for shard_account/tx with blockchain data
- tests for tick_tock tx & tick_tock account
- add mock for TxDescr, support ShardAccount

## [0.0.20](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.19...ton_lib-v0.0.20) - 2025-05-16

### Other

- update emulator interface
- add code_by_version, version_by_code methods
- make VersionHelper public

## [0.0.19](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.18...ton_lib-v0.0.19) - 2025-05-16

### Other

- comment out serde_scylla
- more emulator tests
- up tvm_emulator send_msg interface
- up emulator interface
- init ConfigParams support
- somehow complete block.tlb (with many TODO)
- support BlockInfo tlb
- introduce data_provider
- tmp
- support serde_scylla feature flag, up adapter naming & vm -> tvm

## [0.0.18](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.17...ton_lib-v0.0.18) - 2025-05-06

### Other

- add test for new_with_creds
- cleanup ton_wallet signatures, add test for create_ext_in_msg
- don't enable sys in tests by default
- up sys dep
- cleanup feature=sys deps, finish TonWallet support
- support wallet_msg_body v1-v5 & OutList, OutAction
- moveout client_types to client
- hide Builder & Parser consturctors behind TonCell methods
- add zero_block_id, zero_config as constants
- cleanup macros, init ton_wallet support

## [0.0.17](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.16...ton_lib-v0.0.17) - 2025-05-03

### Other

- add vmstack::push/pop tuple

## [0.0.16](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.15...ton_lib-v0.0.16) - 2025-05-03

### Other

- add jetton_master, jetton_wallet contract support

## [0.0.15](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.14...ton_lib-v0.0.15) - 2025-05-01

### Other

- don't run coverage on MR

## [0.0.14](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.13...ton_lib-v0.0.14) - 2025-04-30

### Other

- Merge pull request #9 from Sild/into-coint-impl

## [0.0.13](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.12...ton_lib-v0.0.13) - 2025-04-27

### Other

- Merge pull request #7 from Sild/add-libs-dict

## [0.0.12](https://github.com/Sild/ton_lib_rs/compare/ton_lib-v0.0.11...ton_lib-v0.0.12) - 2025-04-26

### Other

- add LiteClient, TonlibClient (TLClient)

## [0.0.10](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.9...ton_lib-v0.0.10) - 2025-04-20

### Other

- Build dict bench ([#51](https://github.com/Sild/libs_rs/pull/51))

## [0.0.9](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.8...ton_lib-v0.0.9) - 2025-04-20

### Other

- add TLBRef alias for derive
- use bits_len as alias for adapter=ConstLen

## [0.0.8](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.7...ton_lib-v0.0.8) - 2025-04-19

### Other

- add Coins::zero() constructor
- add TonAddress converters + TLBType, fix TLBDerive for Enums

## [0.0.7](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.6...ton_lib-v0.0.7) - 2025-04-18

### Other

- small fixes after using in external project

## [0.0.6](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.5...ton_lib-v0.0.6) - 2025-04-18

### Fixed

- fix flack test

### Other

- impl Account TLB
- generalize adapters
- support adapter="TLBRef"
- Update adapter interfaces ([#46](https://github.com/Sild/libs_rs/pull/46))

## [0.0.5](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.4...ton_lib-v0.0.5) - 2025-04-14

### Other

- Support dict ([#45](https://github.com/Sild/libs_rs/pull/45))
- cleanup naming, update imports, add TLBRef, TonCellRef now behave like TonCell in TLB context
- cleanup verify_prefix

## [0.0.4](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.3...ton_lib-v0.0.4) - 2025-04-05

### Fixed

- fix formatting

### Other

- add TLB prefix to tlb entities, add tests for dyn_len types ([#43](https://github.com/Sild/libs_rs/pull/43))
- Update export ([#42](https://github.com/Sild/libs_rs/pull/42))
- Add msg address ([#41](https://github.com/Sild/libs_rs/pull/41))

## [0.0.3](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.2...ton_lib-v0.0.3) - 2025-04-01

### Other

- ton_lib_proc_macro, TLBDerive ([#39](https://github.com/Sild/libs_rs/pull/39))
- only TonCell left ([#38](https://github.com/Sild/libs_rs/pull/38))
- implement write/read big_num ([#36](https://github.com/Sild/libs_rs/pull/36))

## [0.0.2](https://github.com/Sild/libs_rs/compare/ton_lib-v0.0.1...ton_lib-v0.0.2) - 2025-03-07

### Other

- init tonlib ([#35](https://github.com/Sild/libs_rs/pull/35))
- release v0.3.1 ([#33](https://github.com/Sild/libs_rs/pull/33))
