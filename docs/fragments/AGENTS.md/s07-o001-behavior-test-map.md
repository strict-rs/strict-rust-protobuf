### Where behavior tests live

- The forked runtime crates keep unit tests inline; cross-crate behavior, conformance, and codegen coverage live under `test-crates/`, driven by the shared `protobuf-test-common` vocabulary.
- Fixture ownership is a one-way flow: `protobuf-codegen-protoc-test` owns the master `.proto` fixtures and `test_*.rs` bodies; `protobuf-codegen-pure-test` copies them at build time; `protobuf-codegen-identical-test` regenerates both backends and diffs the outputs. Edit fixtures only at the master.
- The codegen and parser suites run against the vendored `protoc` (no system install needed); only `test-crates/perftest/vs-cxx`'s C++ comparison needs a system toolchain. Benches and fuzz targets are nightly-only surfaces outside ordinary `cargo test`.
