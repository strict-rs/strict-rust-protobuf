<!-- Do not edit; generated file. -->

`protoc-bin` is glue, not logic: it re-exposes the vendored `protoc` from `protoc-bin-vendored` so workspace tooling can locate the binary and its include path without re-declaring the dependency.

- `src/lib.rs` carries no items; the load-bearing artifact is the `protoc-bin-print-paths` binary, which prints `PROTOC=<path>` and `PROTOBUF_INCLUDE=<path>` lines that `protobuf/regenerate.sh` evaluates into its shell environment. Changing that stdout format breaks regeneration.
- The `protoc-bin-vendored` requirement is pinned exactly in the root `[workspace.dependencies]`, which fixes the `protoc` used to regenerate all checked-in generated code; bumping it can churn every generated file.
