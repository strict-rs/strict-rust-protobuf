<!-- Do not edit; generated file. -->

`protobuf-codegen-protoc-test` is the canonical codegen behavior suite and the master owner of the shared fixtures: hand-written `test_*.rs` bodies paired with `test_*_pb.proto` inputs under `src/{common,v2,v3,google,interop}`.

- `build.rs` regenerates everything on each build with the vendored `protoc` backend; generated `*_pb.rs` and `mod.rs` files are gitignored, never committed. `common/v3` is machine-derived from `common/v2` via `copy_tests_v2_v3` — edit the `common/v2` master, not the derived tree.
- `protobuf-codegen-pure-test` copies these fixtures at build time and `protobuf-codegen-identical-test` diffs both backends over them, so adding or renaming a fixture here lands in all three crates.
- `src/google/protobuf/` holds Google's own `unittest*.proto` conformance fixtures, generated against the repo-root `proto/` includes.
