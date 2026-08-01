<!-- Do not edit; generated file. -->

`protobuf-parse-error-test` is the negative-path parser conformance suite: every `test-data/*.proto` fixture must be rejected by both parser backends, with expected error text recorded per backend.

- Each fixture declares its expectations in magic comments — `// expected protoc: <substring>` and `// expected pure: <substring>` — because the two backends word the same rejection differently; a fixture that parses successfully fails the suite.
- The suite runs the vendored `protoc`, so no system install is needed.
