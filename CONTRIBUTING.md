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
