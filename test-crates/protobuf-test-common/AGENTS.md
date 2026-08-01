<!-- Do not edit; generated file. -->

`protobuf-test-common` is the shared hub of the test suite, consumed from both `[dependencies]` and `[build-dependencies]` of the other test crates.

- `src/build.rs` is a library module (not this crate's build script) of codegen-driver helpers for sibling build scripts: cleaning previously generated files, globbing `.proto` inputs per `v2`/`v3` directory, writing `mod.rs`, and `copy_tests_v2_v3`, which derives each proto3 fixture tree from its proto2 master by rewriting syntax.
- The runtime modules are the assertion vocabulary generated test bodies call: serialize/deserialize round-trips (generated and dynamic), `text_format_tests`, `json_tests`, `reflect_tests`, interop helpers, and `hex`.
- `src/bin/varint-encode.rs` is a debugging aid that prints the varint encoding of an integer.
- Changes here fan out into every codegen test crate's build; expect rebuild fallout across `test-crates/`.
