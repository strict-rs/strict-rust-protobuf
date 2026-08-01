### Per-crate lint regimes

Crates in this fork opt into the workspace lint policy individually. Before editing any file, read the owning crate's `Cargo.toml`:

- A crate with `[lints] workspace = true` is bound by the full policy above, including the panic-free rules for tests.
- A crate without that section keeps upstream rust-protobuf idioms; match the surrounding code's style and do not mix regimes inside one crate.
- Opting a crate into `[lints] workspace = true` is its own deliberate task that carries the complete lint fallout with it, never a drive-by edit inside an unrelated change.
