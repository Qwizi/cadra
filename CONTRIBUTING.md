# Contributing

```bash
git clone https://github.com/Qwizi/cadra
cd cadra
cargo xtask test
```

Before PR: `cargo fmt && cargo clippy --workspace --all-features -- -D warnings && cargo xtask test`.
