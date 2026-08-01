<!-- Do not edit; generated file. -->

`protobuf-test` holds focused runtime integration tests that need no build-time codegen: fixtures are parsed at test time with the pure parser and inspected through dynamic descriptors.

- The `is_initialized_is_always_true` module parses its adjacent `.proto` fixtures and checks each message against the `// YES` / `// NO` expectation markers written above the message definitions; keep the marker comments in sync with the messages when editing the fixtures.
