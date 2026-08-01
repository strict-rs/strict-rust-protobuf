<!-- Do not edit; generated file. -->

This example builds a message entirely at runtime — no generated code and no dependency on `protobuf-codegen`: `main.rs` parses an inline schema with the pure `protobuf-parse` parser, wraps it via `FileDescriptor::new_dynamic`, sets a field through reflection, and checks the wire bytes and text format.

- Its assertions live in `main()`, so they execute under `cargo run`, not the test harness; workspace builds only compile the crate.
- The no-codegen-dependency property is the point of the example; do not add a `build.rs` or a `protobuf-codegen` dependency here.
