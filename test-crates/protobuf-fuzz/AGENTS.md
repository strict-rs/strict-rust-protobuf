<!-- Do not edit; generated file. -->

`protobuf-fuzz` is a library of fuzz entrypoints (`fuzz_target_*` functions over the parse, serialize, JSON, and text-format paths, checking for crashes rather than correctness); the runnable fuzz binaries live in the nested `fuzz/` sub-crate, which is its own excluded workspace with `libfuzzer-sys` bin targets and a committed lockfile.

- `build.rs` regenerates `src/all_types_pb.rs` (gitignored) from `src/all_types_pb.proto` with the pure backend.
- The fuzz binaries run under `cargo fuzz` with a nightly toolchain, not under ordinary `cargo test`; corpus and artifact directories stay untracked.
