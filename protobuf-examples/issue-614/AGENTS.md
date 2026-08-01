<!-- Do not edit; generated file. -->

This crate reproduces the use case from upstream rust-protobuf issue #614: deriving SQL `CREATE TABLE` and `INSERT` statements from protobuf messages via runtime reflection, with oneof fields flattened into `<name>_type`/`<name>_value` columns.

- `src/lib.rs` includes the module generated from `foos.proto` and owns the reflection walkers (`table_name`, `generate_schema_for`, `generate_insert`); the example binary under `examples/` prints their output rather than asserting it.
