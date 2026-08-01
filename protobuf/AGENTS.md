<!-- Do not edit; generated file. -->

The `protobuf` crate is the runtime library that generated code and end users depend on: the wire codec, the message/enum/oneof traits, reflection, text format, unknown fields, and the well-known types.

## Layout

- Wire codec: `coded_input_stream/`, `coded_output_stream/`, `varint/`, `zigzag.rs`, `fixed.rs`, `wire_format.rs`.
- Model traits: `message.rs` / `message_full.rs` / `message_dyn.rs`, `enums.rs` / `enum_full.rs` / `enum_or_unknown.rs`, `oneof.rs` / `oneof_full.rs`, `message_field.rs`.
- Reflection: `reflect/` serves generated and dynamic messages uniformly; `rt/` plus `cached_size.rs`, `lazy.rs`, and `special.rs` are the support surface generated code calls into — `pub` but documented as not public API, so their signatures are a codegen contract, not just a semver question.
- Text format lives in `text_format/`; unknown-field handling in `unknown.rs`; the `bytes`-backed shared types (`chars.rs` and the `#[cfg(feature = "bytes")]` arms) compile only under the `with-bytes` feature.

## Generated sources

- `src/descriptor.rs`, `src/plugin.rs`, `src/rustproto.rs`, `src/doctest_pb.rs`, and `src/well_known_types/**` are checked-in generated files (`@generated` headers). Never hand-edit them; change the inputs under `proto/` or the code generator and rerun `protobuf/regenerate.sh`, which builds `protobuf-codegen` and `protoc-bin` and drives `protoc` with the `protoc-gen-rs` plugin.
- `build.rs` writes `$OUT_DIR/version.rs`, including a per-version marker constant that generated code references to assert runtime compatibility, so the crate version is itself part of the codegen contract.

## Tests

- Unit tests live inline beside the code. Behavioral and conformance coverage lives in `test-crates/`, so runtime changes surface fallout there; rerun the codegen suites after touching the codec, reflection, or `rt/`.
