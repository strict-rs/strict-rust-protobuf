<!-- Do not edit; generated file. -->

The `perftest-bytes` crate benchmarks the `with-bytes` zero-copy parse path against owned `String`/`Vec<u8>` fields over repeated string/bytes payloads.

- The lib compiles to nothing unless the `bytes` feature is enabled, and `benches/vs.rs` additionally gates on the `rustc_nightly` cfg plus `#![feature(test)]`; unlike the sibling `misc` crate, this crate's `build.rs` does not emit that cfg itself, so the bench body needs the cfg supplied externally.
- `build.rs` regenerates `src/messages.rs` (gitignored) from `src/messages.proto` with the pure backend.
