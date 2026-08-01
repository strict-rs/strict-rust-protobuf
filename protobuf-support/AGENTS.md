<!-- Do not edit; generated file. -->

The `protobuf-support` crate is shared support code for the other protobuf crates; its own docs state that none of it is public API — `protobuf`, `protobuf-parse`, and the codegen crates depend on exact behavior, but nothing here is a stability promise to end users.

- `lexer/` is the tokenizer shared by the `.proto` parser and the text-format parser: string/number/float literals, source locations, and a per-language parsing mode.
- `json_name.rs` mirrors C++ protobuf's `ToJsonName()`; changing its behavior diverges JSON field naming from Google's implementation.
- `text_format.rs` owns text-format byte/string escaping; `toposort.rs` provides the dependency-ordering helper with a typed cycle error.
- Tests are inline `#[cfg(test)]` modules beside each module.
