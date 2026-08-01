<!-- Do not edit; generated file. -->

`protobuf-parse` parses `.proto` file definitions (not wire-format text) into `protobuf::descriptor` types and is designed to be consumed through `protobuf-codegen`; its own docs declare it has no stable API.

- Two interchangeable backends sit behind the `Parser` builder: `pure/` (lexer, AST in `pure/model.rs`, AST-to-descriptor conversion in `pure/convert/`) and `protoc/` (shells out to a `protoc` binary and reads the descriptor set back).
- Behavioral parity between the backends is enforced from outside: `test-crates/protobuf-codegen-identical-test` pins identical positive output and `test-crates/protobuf-parse-error-test` pins that both backends reject the same invalid inputs (with per-backend expected error text). Parser changes must keep both green.
- `tests/bundled_proto_consistent.rs` pins the crate's bundled `.proto` copies against the reference tree; keep bundled protos in sync through that test rather than ad-hoc edits.
- The `parse-and-typecheck` bin is a debugging aid, not public interface.
