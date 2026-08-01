### Workspace map (flat layout)

- Runtime and support: `protobuf/` (wire codec, message traits, reflection, text format, well-known types), `protobuf-support/` (shared lexer and helpers; explicitly not public API), `protoc-bin/` (re-exposes the vendored `protoc` binary and include path).
- Toolchain: `protobuf-codegen/` (`.proto` to Rust generator: the `Codegen` build-script API plus the `protoc-gen-rs` plugin bin), `protobuf-parse/` (`.proto` parsing with interchangeable pure-Rust and `protoc` backends), `protobuf-json-mapping/` (proto3 JSON mapping over reflection).
- Examples: `protobuf-examples/{customize-serde,dynamic,pure-vs-protoc,vs-prost,issue-614}` — each demonstrates one integration pattern and carries its own generated guide.
- Test suites: `test-crates/` — the shared `protobuf-test-common` hub, the codegen backend suites (`protobuf-codegen-{protoc,pure,identical}-test`), `protobuf-parse-error-test`, `protobuf-test`, `protobuf-fuzz`, and `perftest/{bytes,misc,vs-cxx}`; `test-crates/interop/cxx/` is a non-member C++ fixture directory consumed by the codegen suites.
- Automation: `stask/` (the composed `just` command surface; see `stask/AGENTS.md`), `ci-gen/` (the retained upstream CI-YAML generator; see `ci-gen/AGENTS.md`).
- Proto assets: `proto/` (bundled `google/protobuf/*.proto`, `rustproto.proto`, `doctest_pb.proto` — the include root for regeneration and Google fixtures), `google-protobuf-all-protos/` (upstream proto tree snapshot with its own `update.sh`).
