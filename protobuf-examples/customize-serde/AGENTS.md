<!-- Do not edit; generated file. -->

This example shows how to inject `serde` derives and attributes into generated code from `build.rs` with a `protobuf_codegen::CustomizeCallback`, since rust-protobuf dropped built-in serde support in favor of `protobuf-json-mapping`.

- `build.rs` implements the callback: derives on messages, `serialize_with`/`deserialize_with` on enum fields (because `EnumOrUnknown` needs external serializers), and `#[serde(skip)]` on special fields; it generates from `src/customize_example.proto` into `$OUT_DIR`.
- `src/lib.rs` includes the generated module and defines the enum serializer functions the injected attributes reference by crate-relative path; its inline test round-trips a message through `serde_json`.
- `protobuf-codegen`'s docs link here as the canonical customize-callback example; keep the two in sync when the callback API changes.
