# Contributing

Use stable Rust on Linux. Before opening a pull request, run the checks below and describe the kernels and architectures tested.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
cargo audit
```

Provide small parser fixtures for malformed or unavailable host data. Keep English and French locale keys in sync. Use an isolated environment if recording screenshots or traces.


## Publish an update

Bump the package version in Cargo.toml and Cargo.lock, update docs/release-notes.md and the README download links, then merge the tested changes into main. Linux CI publishes the version as a GitHub Release only after x86_64, ARM64 and audit checks pass. Existing releases are never overwritten. The release tag matches v<package-version> and includes both archives, both Debian packages and SHA256SUMS. The updater discovers these published releases; source commits alone do not trigger client updates. Keep the qbpg executable at the archive root and preserve asset naming for updater compatibility.
