<!-- Do not edit; generated file. -->

This crate is a documentation-first comparison of rust-protobuf and `prost`: `build.rs` generates the same two protos with both toolchains, `lib.rs` includes both generated trees, and the `//!` doc carries the feature-by-feature comparison prose.

- `README.md` is the `cargo-sync-readme` mirror of the `//!` doc; edit the doc, not the README.
- The inline test constructs both crates' message types side by side to keep both APIs compiling; inspect the two generated forms with `cargo expand -p protobuf-examples-vs-prost`.
