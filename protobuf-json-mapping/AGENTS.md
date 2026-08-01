<!-- Do not edit; generated file. -->

`protobuf-json-mapping` implements the Google proto3 JSON mapping over the `protobuf` reflection layer — it is rust-protobuf's JSON story and hand-writes its JSON, depending on no JSON library.

- `print.rs` and `parse.rs` own the two directions, each with an options struct; both special-case the well-known types (`Any`, `Duration`, `Timestamp`, `Struct`/`Value`, the wrappers, `FieldMask`).
- Support codecs live beside them: `base64.rs` (bytes fields), `float.rs` (`NaN`/`Infinity` spec forms), `rfc_3339.rs` (timestamps), `well_known_wrapper.rs`.
- Because everything goes through reflection, generated and dynamic messages behave identically; conformance-style coverage lives in `test-crates/` through the `protobuf-test-common` JSON test vocabulary.
