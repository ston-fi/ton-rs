# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.7](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.6...ton_macros-v0.2.7) - 2026-12-25

### Other

- release ([#256](https://github.com/ston-fi/ton-rs/pull/256))
- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

## [0.2.7](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.6...ton_macros-v0.2.7) - 2026-12-25

### Other

- Update Rust dependencies, migrate derive parsing to syn 3 and refresh agent guides ([#258](https://github.com/ston-fi/ton-rs/pull/258))

### Changed

- Parse `TLB` and `FromTVMStack` attributes directly with `syn 3`. Invalid TLB field options now produce a compile error at the option instead of a derive panic.

## [0.2.6](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.5...ton_macros-v0.2.6) - 2026-10-29

### Other

- support adapters for FromTVMStack ([#249](https://github.com/ston-fi/ton-rs/pull/249))

### Added

- Add field-level `FromTVMStack` TLB adapters for Cell/Slice values, including `InternalAddress` and `NullableAddress`.

## [0.2.5](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.4...ton_macros-v0.2.5) - 2026-10-28

### Other

- cache native builds and gate releases ([#247](https://github.com/ston-fi/ton-rs/pull/247))
- to_tvm_stack for numerics + numeric method_name ([#246](https://github.com/ston-fi/ton-rs/pull/246))

### Added

- Add `#[ton_method(id = ...)]` for explicit numeric selectors in generated get methods.

## [0.2.4](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.3...ton_macros-v0.2.4) - 2026-10-27

### Other

- make ton-rs helpers discoverable to agents ([#244](https://github.com/ston-fi/ton-rs/pull/244))

## [0.2.3](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.2...ton_macros-v0.2.3) - 2026-09-23

### Other

- Ton ledger ([#228](https://github.com/ston-fi/ton-rs/pull/228))

## [0.2.2](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.1...ton_macros-v0.2.2) - 2026-09-01

### Other

- Implement #NI: Support TonABI-generated contracts ([#225](https://github.com/ston-fi/ton-rs/pull/225))

### Added

- Added `#[ton_method(name = "...")]` for exact get-method names within `#[ton_methods]` blocks.

## [0.2.1](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.2.0...ton_macros-v0.2.1) - 2026-08-29

### Other

- Ton ni update msrv ci ([#221](https://github.com/ston-fi/ton-rs/pull/221))

## [0.1.2](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.1.1...ton_macros-v0.1.2) - 2026-06-20

### Other

- From tvm stack update ([#207](https://github.com/ston-fi/ton-rs/pull/207))

## [0.1.1](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.1.0...ton_macros-v0.1.1) - 2026-06-19

### Other

- move crates to /crates

## [0.0.9](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.8...ton_macros-v0.0.9) - 2026-01-14

### Other

- BE 3102 ([#171](https://github.com/ston-fi/ton-rs/pull/171))

## [0.0.8](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.7...ton_macros-v0.0.8) - 2025-12-28

### Fixed

- fix TVMTuple TLB ([#166](https://github.com/ston-fi/ton-rs/pull/166))

## [0.0.7](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.6...ton_macros-v0.0.7) - 2025-12-23

### Other

- FromTVMStack, ToTVMStack, #[ton_methods] macro

## [0.0.6](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.5...ton_macros-v0.0.6) - 2025-12-17

### Other

- Tvm result macros ([#152](https://github.com/ston-fi/ton-rs/pull/152))

## [0.0.5](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.4...ton_macros-v0.0.5) - 2025-12-09

### Other

- cell boc hex to TLBEnumOutOfOptions for debugging ([#148](https://github.com/ston-fi/ton-rs/pull/148))

## [0.0.4](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.3...ton_macros-v0.0.4) - 2025-12-08

### Fixed

- fix corner case if enum variant is enum itself

### Other

- derive From<Variant> for boxed types
- Support tlb templates ([#125](https://github.com/ston-fi/ton-rs/pull/125))

## [0.0.3](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.2...ton_macros-v0.0.3) - 2025-11-29

### Other

- Update rust version ([#141](https://github.com/ston-fi/ton-rs/pull/141))

## [0.0.2](https://github.com/ston-fi/ton-rs/compare/ton_macros-v0.0.1...ton_macros-v0.0.2) - 2025-10-21

### Other

- typos fix

## [0.0.23](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.22...ton_lib_macros-v0.0.23) - 2025-08-20

### Other

- make build works without tonlibjson feature & speedup build

## [0.0.22](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.21...ton_lib_macros-v0.0.22) - 2025-06-30

### Fixed

- fix rust 1.80 formatting
- fix FutureSplitMerge TLB impl

## [0.0.17](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.16...ton_lib_macros-v0.0.17) - 2025-06-02

### Other

- from_slice -> from_slice_sized, as_mut_mut -> as_smth_mut
- support ConfigParams
- cleanup tvm_emulator

## [0.0.16](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.15...ton_lib_macros-v0.0.16) - 2025-05-21

### Other

- rename TLBType -> TLB

## [0.0.15](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.14...ton_lib_macros-v0.0.15) - 2025-05-21

### Other

- TLBDerive for enum produces as_X, as_mut_X, is_X, From<variant> impls

## [0.0.14](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.13...ton_lib_macros-v0.0.14) - 2025-05-16

### Other

- support BlockInfo tlb
- tmp
- support serde_scylla feature flag, up adapter naming & vm -> tvm

## [0.0.13](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.12...ton_lib_macros-v0.0.13) - 2025-05-06

### Other

- hide Builder & Parser consturctors behind TonCell methods
- add zero_block_id, zero_config as constants
- cleanup macros, init ton_wallet support

## [0.0.12](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.11...ton_lib_macros-v0.0.12) - 2025-05-03

### Other

- update contract signature, handle no-libs in tl-response properly

## [0.0.11](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.10...ton_lib_macros-v0.0.11) - 2025-05-03

### Other

- add jetton_master, jetton_wallet contract support

## [0.0.10](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.9...ton_lib_macros-v0.0.10) - 2025-05-01

### Other

- don't run coverage on MR

## [0.0.9](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.8...ton_lib_macros-v0.0.9) - 2025-04-30

### Other

- Merge pull request #9 from Sild/into-coint-impl

## [0.0.8](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.7...ton_lib_macros-v0.0.8) - 2025-04-27

### Other

- Merge pull request #7 from Sild/add-libs-dict

## [0.0.7](https://github.com/Sild/ton_lib_rs/compare/ton_lib_macros-v0.0.6...ton_lib_macros-v0.0.7) - 2025-04-26

### Fixed

- fix package description
- fix releases
- fix projects description

## [0.0.6](https://github.com/Sild/libs_rs/compare/ton_lib_proc_macro-v0.0.5...ton_lib_proc_macro-v0.0.6) - 2025-04-20

### Fixed

- fix formatting

### Other

- add TLBRef alias for derive
- use bits_len as alias for adapter=ConstLen

## [0.0.5](https://github.com/Sild/libs_rs/compare/ton_lib_proc_macro-v0.0.4...ton_lib_proc_macro-v0.0.5) - 2025-04-19

### Other

- add TonAddress converters + TLBType, fix TLBDerive for Enums

## [0.0.4](https://github.com/Sild/libs_rs/compare/ton_lib_proc_macro-v0.0.3...ton_lib_proc_macro-v0.0.4) - 2025-04-18

### Other

- impl Account TLB
- generalize adapters
- support adapter="TLBRef"
- Update adapter interfaces ([#46](https://github.com/Sild/libs_rs/pull/46))

## [0.0.3](https://github.com/Sild/libs_rs/compare/ton_lib_proc_macro-v0.0.2...ton_lib_proc_macro-v0.0.3) - 2025-04-14

### Other

- Support dict ([#45](https://github.com/Sild/libs_rs/pull/45))

## [0.0.2](https://github.com/Sild/libs_rs/compare/ton_lib_proc_macro-v0.0.1...ton_lib_proc_macro-v0.0.2) - 2025-04-05

### Other

- Update export ([#42](https://github.com/Sild/libs_rs/pull/42))
- Add msg address ([#41](https://github.com/Sild/libs_rs/pull/41))

## [0.0.1](https://github.com/Sild/libs_rs/releases/tag/ton_lib_proc_macro-v0.0.1) - 2025-04-01

### Other

- ton_lib_proc_macro, TLBDerive ([#39](https://github.com/Sild/libs_rs/pull/39))
