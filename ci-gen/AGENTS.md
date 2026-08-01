<!-- Do not edit; generated file. -->

`ci-gen` is the upstream rust-protobuf CI generator retained by the fork: a zero-dependency binary that assembles a GitHub Actions job matrix in Rust (`ghwf.rs` workflow model, `actions.rs` step builders, `yaml.rs` serializer, `install_protobuf.rs`, `cargo_sync_readme.rs`) and writes it to `.github/workflows/ci.yml`; `--check` regenerates in memory and asserts equality with the file on disk.

- Running the binary overwrites `.github/workflows/ci.yml`. The workflow files under `.github/workflows/` also serve as template gate policy inputs (`[gates].github` in the root `template.config.toml`), so do not run `ci-gen` as part of routine work.
- Rewiring, retiring, or re-adopting this generator is a repository-ownership decision to surface, never a drive-by change made because a tool reports it unreferenced.
