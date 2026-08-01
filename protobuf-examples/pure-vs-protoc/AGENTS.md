<!-- Do not edit; generated file. -->

This example generates the same `src/protos/example.proto` twice from `build.rs` — once with `.protoc()` and once with `.pure()` — and `main.rs` deliberately mixes types from the two generated trees to show they interoperate on the wire.

- `src/protos/mod.rs` is a committed module that `include!`s both `$OUT_DIR` trees (`generated_with_pure`, `generated_with_native`); the `.protoc()` leg needs a `protoc` binary at build time.
- Assertions live in `main()`, so they execute under `cargo run`; workspace builds only compile the crate.
