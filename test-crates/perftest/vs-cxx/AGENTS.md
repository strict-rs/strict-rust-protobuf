<!-- Do not edit; generated file. -->

`rust-protobuf-perftest` is the whole-message throughput benchmark and the rust-vs-C++ comparison harness: the `rust-protobuf-perftest` binary loads `perftest_data.pbbin` and measures write, read, and read-reuse per field group with a fixed-seed RNG.

- `build.rs` regenerates `perftest_data.rs` (gitignored) from `perftest_data.proto` with the pure backend; the `.pbbin` input is produced from `perftest_data.pbtxt` by the crate's shell scripts.
- The C++ side (`perftest-cxx.cxx` plus the `build-perftest*.sh` scripts) is not built by cargo and needs a system `protoc`, `clang++`, and `libprotobuf`, unlike the codegen test crates, which use the vendored `protoc`.
