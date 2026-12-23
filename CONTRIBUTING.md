# Contributing to weeger

Fixes to the feedback logic belong in [Reede](https://github.com/tectic-ai/reede),
where the code lives. Examples, documentation and questions about feedback belong
here. If you are unsure, open the issue here.

Use Rust 1.89 or newer and run:

```sh
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --example feedback
cargo run --locked --example suite
```

Both examples exit non-zero when a check has an unexpected outcome. Do not commit
real customer text, ratings or credentials.
