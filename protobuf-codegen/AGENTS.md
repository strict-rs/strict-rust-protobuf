<!-- Do not edit; generated file. -->

`protobuf-codegen` turns `.proto` files into Rust targeting the `protobuf` runtime, consumed as a library from downstream `build.rs` scripts through the `Codegen` builder and shipped as the `protoc-gen-rs` plugin binary for `protoc`.

## Layout

- `codegen/` owns the `Codegen` builder, including the pure-parser vs `protoc` backend selection.
- `emitter/` is the emitter (named around the `gen` keyword reserved by edition 2024), one module per generated construct (`message`, `enums`, `oneof`, `extensions`, `map`, the `field/` family, file and `mod.rs` emission, `code_writer`, and the `rust/` identifier/path machinery); `emitter/all.rs` is the shared assembly funnel.
- `customize/` owns the `Customize` options and the `CustomizeCallback` hooks that let build scripts inject attributes into generated code; `protobuf-examples/customize-serde` is the canonical callback example linked from this crate's docs — keep the two in sync when the callback API changes.
- `compiler_plugin.rs` and `protoc_gen_rs.rs` implement the protoc plugin protocol behind the thin `protoc-gen-rs` bin shim.

## Editing rules

- Emitter changes ripple into every generated file: rerun the suites under `test-crates/` (`protobuf-codegen-protoc-test`, `protobuf-codegen-pure-test`, and `protobuf-codegen-identical-test`, which diffs the two backends against each other), and rerun `protobuf/regenerate.sh` when the output shape of the bundled protos changes.
- Parsing behavior belongs in `protobuf-parse`, which this crate consumes; do not fork parser logic into the emitter.
