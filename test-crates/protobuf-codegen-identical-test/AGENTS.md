<!-- Do not edit; generated file. -->

`protobuf-codegen-identical-test` proves the `protoc`-backed and pure-Rust backends produce identical output: `tests/diff.rs` regenerates the `protobuf-codegen-protoc-test` fixture trees (and its own `test-data/`) with both backends into temp dirs, normalizes the generated files and descriptor sets, and diffs them pairwise.

- All logic lives in `tests/diff.rs` at test time; there is no `build.rs` and the lib target is empty by design.
- A `.proto` may carry a `@skip-codegen-identical-test` marker to record a known, tolerated divergence; prefer fixing the divergence over adding markers.
- It reads fixtures directly out of `test-crates/protobuf-codegen-protoc-test/src/**` and `test-crates/interop/cxx/`, so fixture moves there break this crate; it uses the vendored `protoc` and shells out to `diff` for failure output.
