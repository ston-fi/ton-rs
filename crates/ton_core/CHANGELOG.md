# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.14](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.13...ton_core-v0.3.14) - 2026-12-25

### Other

- release ([#256](https://github.com/ston-fi/ton-rs/pull/256))
- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

## [0.3.14](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.13...ton_core-v0.3.14) - 2026-12-25

### Other

- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

## [0.3.13](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.12...ton_core-v0.3.13) - 2026-12-22

### Added

- *(ton)* support historical state selection and configurable getter time ([#255](https://github.com/ston-fi/ton-rs/pull/255))

### Added

- Add `StateProvider::cache_stats` with an empty default for existing providers.
- Add optional `StateProvider::load_state_at` for historical reads bounded by LT
  and masterchain height. The default implementation reports unsupported selection.
- Add optional `EmulatorGetMethodRequest::unix_time` and `config_mc_seqno` for providers
  supporting explicit NOW and historical configuration selection.

## [0.3.12](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.11...ton_core-v0.3.12) - 2026-11-16

### Added

- *(ton)* expose raw TVM execution and add named program wrappers ([#253](https://github.com/ston-fi/ton-rs/pull/253))

## [0.3.11](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.10...ton_core-v0.3.11) - 2026-10-29

### Other

- support adapters for FromTVMStack ([#249](https://github.com/ston-fi/ton-rs/pull/249))

## [0.3.10](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.9...ton_core-v0.3.10) - 2026-10-28

### Other

- cache native builds and gate releases ([#247](https://github.com/ston-fi/ton-rs/pull/247))
- to_tvm_stack for numerics + numeric method_name ([#246](https://github.com/ston-fi/ton-rs/pull/246))

## [0.3.9](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.8...ton_core-v0.3.9) - 2026-10-27

### Other

- make ton-rs helpers discoverable to agents ([#244](https://github.com/ston-fi/ton-rs/pull/244))

## [0.3.8](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.7...ton_core-v0.3.8) - 2026-10-23

### Added

- *(ton)* add TEP-89 wallet discovery message codecs ([#242](https://github.com/ston-fi/ton-rs/pull/242))

## [0.3.7](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.6...ton_core-v0.3.7) - 2026-10-02

### Other

- Implement #NI: Add nullable Tolk address adapter ([#238](https://github.com/ston-fi/ton-rs/pull/238))

### Added

- `NullableAddress` TLB adapter matches Tolk `address?` for nullable standard internal addresses, without a `Maybe` bit, and preserves `Some(0:0)` separately from `None`.

## [0.3.6](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.5...ton_core-v0.3.6) - 2026-10-02

### Other

- add InternalAddress TLB adapter ([#236](https://github.com/ston-fi/ton-rs/pull/236))

### Added

- `InternalAddress` TLB adapter preserves standard internal `0:0` and rejects null, external, variable-length and anycast addresses and out-of-range workchains.

## [0.3.5](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.4...ton_core-v0.3.5) - 2026-09-28

### Fixed

- harden BoC parsing against untrusted input ([#234](https://github.com/ston-fi/ton-rs/pull/234))

### Fixed

- `BoC::from_bytes` treats its input as untrusted. Header counts must be backed by the input before
  anything is allocated, root and ref indices are bounds-checked, the index and CRC32C are verified,
  and trailing bytes are rejected. Malformed BoCs used to panic, abort on allocation, or overflow the stack.
- Parsed cells are checked the way the TON node checks them: exotic cell layouts, level masks,
  Merkle proof and update hashes and depths, and a cell depth limit of 1024.
- Pruned branches with level masks 2, 4, 5 and 6 hash correctly.
- Dropping a deep cell tree no longer overflows the stack.

### Changed

- `CellBuilder` accepts pruned branches of every level mask and rejects Merkle updates and library
  cells with a wrong layout. The 200-bit pruned branch special case is removed: such cells could not be hashed.

## [0.3.4](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.3...ton_core-v0.3.4) - 2026-09-25

### Other

- Fix #231: Keep HIDAPI thread alive across Ledger reconnections ([#232](https://github.com/ston-fi/ton-rs/pull/232))

## [0.3.3](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.2...ton_core-v0.3.3) - 2026-09-23

### Other

- fix renamed example references and document fund risks
- Ton ledger ([#228](https://github.com/ston-fi/ton-rs/pull/228))

## [0.3.2](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.1...ton_core-v0.3.2) - 2026-09-01

### Other

- Implement #NI: Support TonABI-generated contracts ([#225](https://github.com/ston-fi/ton-rs/pull/225))
- update default IPFS gateway ([#224](https://github.com/ston-fi/ton-rs/pull/224))

## [0.3.1](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.3.0...ton_core-v0.3.1) - 2026-08-29

### Other

- Ton ni update msrv ci ([#221](https://github.com/ston-fi/ton-rs/pull/221))

### Added

- `ContractState` implements Serde serialization when the `serde` feature is enabled.

### Changed

- **Breaking:** Open errors, cell/address enums, provider requests/results, and returned contract state are now `#[non_exhaustive]`; construct `ContractState` through `ContractState::new` and its strip-option `with_*` setters.
- **Breaking:** Replaced `TonProvider` with separate `StateProvider` and `EmulationProvider` extension points and provider-neutral emulator request and result types.
- **Breaking:** Renamed `TonContractState` to `ContractState`.
- **Breaking:** Renamed `EmulatorGetMethodRequest::by_address` to `new_with_address` and `with_custom_state` to `new_with_state`.
- **Breaking:** `EmulatorContractState::Custom` and `EmulatorGetMethodRequest::new_with_state` now share state through `Arc<ContractState>`.
- `EmulationProvider::requires_resolved_state` lets providers delegate address-based state resolution to the client's configured `StateProvider`.
- **Breaking:** `EmulatorGetMethodSuccess::with_diagnostics` is replaced by the consuming `with_diagnostic`, which adds native diagnostics to the common response created by `new`.

## [0.2.1](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.2.0...ton_core-v0.2.1) - 2026-08-27

### Other

- add serde for public enums ([#217](https://github.com/ston-fi/ton-rs/pull/217))

## [0.2.0](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.1.4...ton_core-v0.2.0) - 2026-07-25

### Other

- Refactor #NI: Make hashes and addresses copyable ([#213](https://github.com/ston-fi/ton-rs/pull/213))

## [0.1.4](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.1.3...ton_core-v0.1.4) - 2026-07-21

### Other

- Up sys ([#211](https://github.com/ston-fi/ton-rs/pull/211))

## [0.1.3](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.1.2...ton_core-v0.1.3) - 2026-06-20

### Other

- release ([#204](https://github.com/ston-fi/ton-rs/pull/204))
- fix packaged resource paths ([#205](https://github.com/ston-fi/ton-rs/pull/205))

## [0.1.2](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.1.1...ton_core-v0.1.2) - 2026-06-19

### Other

- up core version
- move crates to /crates
- Ton methods naming update ([#202](https://github.com/ston-fi/ton-rs/pull/202))

## [0.0.18](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.17...ton_core-v0.0.18) - 2026-01-19

### Other

- remove TLB derive from Coins

## [0.0.17](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.16...ton_core-v0.0.17) - 2026-01-14

### Other

- add NATIVE alias for TonAddress
- BE 3102 ([#171](https://github.com/ston-fi/ton-rs/pull/171))

## [0.0.16](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.15...ton_core-v0.0.16) - 2025-12-28

### Fixed

- fix TVMTuple TLB ([#166](https://github.com/ston-fi/ton-rs/pull/166))

## [0.0.15](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.14...ton_core-v0.0.15) - 2025-12-24

### Fixed

- fix EitherRefLayout::Native branch detection

## [0.0.14](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.13...ton_core-v0.0.14) - 2025-12-23

### Other

- FromTVMStack, ToTVMStack, #[ton_methods] macro

## [0.0.13](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.12...ton_core-v0.0.13) - 2025-12-17

### Other

- ton_contract! supports ContractDataType as template argument
- Testnet constants ([#150](https://github.com/ston-fi/ton-rs/pull/150))

## [0.0.12](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.11...ton_core-v0.0.12) - 2025-12-09

### Other

- cell boc hex to TLBEnumOutOfOptions for debugging ([#148](https://github.com/ston-fi/ton-rs/pull/148))

## [0.0.11](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.10...ton_core-v0.0.11) - 2025-12-08

### Fixed

- fix corner case if enum variant is enum itself

### Other

- cleanup & fix ton_cell_num ([#147](https://github.com/ston-fi/ton-rs/pull/147))
- Tvmresult trait extending ([#146](https://github.com/ston-fi/ton-rs/pull/146))
- use fastnum instead of bignum in tvm ([#145](https://github.com/ston-fi/ton-rs/pull/145))
- derive From<Variant> for boxed types
- add TLBEitherRef::new_ref
- add TonAddress::is_zero
- Support tlb templates ([#125](https://github.com/ston-fi/ton-rs/pull/125))
- expose bitstring representation of cell data ([#144](https://github.com/ston-fi/ton-rs/pull/144))
- add enum example

## [0.0.10](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.9...ton_core-v0.0.10) - 2025-11-29

### Other

- Dynamic libs loading + emulator pool
- Update rust version ([#141](https://github.com/ston-fi/ton-rs/pull/141))
- expose cell type in builder and parser ([#133](https://github.com/ston-fi/ton-rs/pull/133))

## [0.0.9](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.8...ton_core-v0.0.9) - 2025-11-21

### Other

- Be 2795 dynamically configurable pools ([#126](https://github.com/ston-fi/ton-rs/pull/126))

## [0.0.8](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.7...ton_core-v0.0.8) - 2025-11-20

### Other

- impl From<String> for TonAddress
- clonable cell parser ([#127](https://github.com/ston-fi/ton-rs/pull/127))

## [0.0.7](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.6...ton_core-v0.0.7) - 2025-11-10

### Fixed

- fix typo in readme

### Other

- up badges in readme

## [0.0.6](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.5...ton_core-v0.0.6) - 2025-10-31

### Other

- TonCell::deep_copy ([#111](https://github.com/ston-fi/ton-rs/pull/111))

## [0.0.5](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.4...ton_core-v0.0.5) - 2025-10-28

### Other

- fastnum simplification - fastnum signed writes as unsigned ([#115](https://github.com/ston-fi/ton-rs/pull/115))

## [0.0.4](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.3...ton_core-v0.0.4) - 2025-10-27

### Fixed

- fix signed fastnum overflow ([#117](https://github.com/ston-fi/ton-rs/pull/117))

## [0.0.3](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.2...ton_core-v0.0.3) - 2025-10-27

### Other

- add fastnum I/U 128,256,512 to tlb_num ([#114](https://github.com/ston-fi/ton-rs/pull/114))
- additional unwraps fould
- rm panic

## [0.0.2](https://github.com/ston-fi/ton-rs/compare/ton_core-v0.0.1...ton_core-v0.0.2) - 2025-10-21

### Other

- typos fix

### Other

- add extra currency support

## [0.0.8](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.7...ton_lib_core-v0.0.8) - 2025-08-20

### Fixed

- fix clippy

### Other

- add TVMResult trait
- make build works without tonlibjson feature & speedup build

## [0.0.7](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.6...ton_lib_core-v0.0.7) - 2025-08-15

### Other

- support Eq for SimpleLib

## [0.0.6](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.5...ton_lib_core-v0.0.6) - 2025-07-23

### Fixed

- fixed readme, added transaction link to example

### Other

- rewrite contract_client
- Upgraded readme
- up readme

## [0.0.5](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.4...ton_lib_core-v0.0.5) - 2025-07-07

### Other

- calc hash using queue
- remove unused deps
- up deps
- add cache for emulate_get_method

## [0.0.4](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.3...ton_lib_core-v0.0.4) - 2025-07-01

### Other

- add TonAddress::ZERO serial test
- review fixes
- lazy_load for cell_hash

## [0.0.3](https://github.com/Sild/ton_lib_rs/compare/ton_lib_core-v0.0.2...ton_lib_core-v0.0.3) - 2025-06-30

### Fixed

- fix rust 1.80 formatting
- fix FutureSplitMerge TLB impl
- fix build
- fix build
- fix Cargo.toml
- fix CI bage
- fix releases

### Other

- up ton_lib_core
- support jetton, nft, sbt, cleanup deps ([#66](https://github.com/Sild/ton_lib_rs/pull/66))
- try fix build
- add include for ton_lib_core
- tonlib -> ton_lib
- Dev ([#64](https://github.com/Sild/ton_lib_rs/pull/64))
- cleanup tvm_emulator
- tmp
- support serde_scylla feature flag, up adapter naming & vm -> tvm
- hide Builder & Parser consturctors behind TonCell methods
- up readme
- up build bage link
- add coverage & bages
- restruct tvm_emulator mod, prepare struct for tx_emulator
- rename tlj->tl client
- support TVMStack (as TLBType), TVMEmulator (run_get_method, send_int_msg, send_ext_msg)
- disable integration tests in github
- restruct project, move ton_lib to root folder
- up readme
- ton_lib_proc_macro, TLBDerive ([#39](https://github.com/Sild/ton_lib_rs/pull/39))
- init tonlib ([#35](https://github.com/Sild/ton_lib_rs/pull/35))
- init ton_lib ([#32](https://github.com/Sild/ton_lib_rs/pull/32))
- move crate to root ([#30](https://github.com/Sild/ton_lib_rs/pull/30))
- up readme
- rename autoreturn-pool -> auto_pool (dashes are evil)
- return dash back =( ([#17](https://github.com/Sild/ton_lib_rs/pull/17))
- merge dev ([#11](https://github.com/Sild/ton_lib_rs/pull/11))
- Init
- Initial commit
