<!-- Do not edit; generated file. -->

`protobuf-codegen-pure-test` is the pure-Rust-backend twin of `protobuf-codegen-protoc-test`: its `build.rs` copies that crate's `.proto` inputs and `test_*.rs` bodies, then regenerates the code with the pure backend — no `protoc` anywhere in its build.

- Everything under `src/` that looks like a fixture is a stamped copy (`// @generated`, `// copied from ...`) and is gitignored; make fixture and test-body edits in `protobuf-codegen-protoc-test`, never here.
- Keeping the dependency list free of `protoc-bin-vendored` is the crate's point; do not add protoc-dependent steps to its build.
