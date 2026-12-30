# Contributing to weeger

Fixes, examples, documentation and questions about feedback belong here. Limits, receipts
and verification belong in [Reede](https://github.com/tectic-ai/reede).

Use Rust 1.89 or newer and run:

```sh
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --example feedback
```

Each example exits non-zero when a check has an unexpected outcome. Do not commit
real customer text, ratings or credentials.
