## This Repository: strict-rust-protobuf

- This repository is the `strict-rs` hard fork of `stepancheg/rust-protobuf`: a pure-Rust Protocol Buffers implementation (runtime, code generator, `.proto` parser, JSON mapping) migrated onto the `rust-template` workflow with a flat workspace layout.
- Upstream rust-protobuf declared itself end-of-life; this fork maintains the implementation under the strict Rust ecosystem. `README.md`, `CHANGELOG.md`, `doc/`, and `BUGREPORTING.md` retain upstream prose and history.
- The product is the protobuf crate family at the repository root (`protobuf`, `protobuf-support`, `protobuf-codegen`, `protobuf-parse`, `protobuf-json-mapping`, `protoc-bin`); `protobuf-examples/` and `test-crates/` carry examples and conformance/regression suites; `ci-gen` and `stask` are repository automation.
- Every workspace member directory carries its own generated `AGENTS.md` with crate-specific guidance layered on top of this file; read the member guide before editing inside a crate.
