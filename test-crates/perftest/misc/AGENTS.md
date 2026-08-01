<!-- Do not edit; generated file. -->

The `protobuf-perftest-misc` crate micro-benchmarks `CodedInputStream`/`CodedOutputStream` primitives (varint and raw-byte reads, buffered writes, well-known-type serialization) independent of any generated message types.

- `build.rs` probes the toolchain and emits the `rustc_nightly` cfg; the benches under `benches/` are nightly-only (`#![feature(test)]`).
- `src/bin/read_varint.rs` is the stable-toolchain alternative: a standalone varint read-throughput harness.
