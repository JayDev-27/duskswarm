# Contributing

Thanks for looking. Duskswarm is a small Rust game with a deterministic,
rendering-free simulation core (`src/lib.rs`, zero dependencies). The
client, benchmark, audit bot, and GIF renderer all drive that same core.

## Setup

```sh
cargo test --no-default-features   # sim tests, no window needed
cargo run --release                # play (WASD/arrows, 1/2/3 or click)
cargo run --release --bin bench    # performance numbers
cargo run --release --bin audit    # headless balance bot, 10-min run
```

## Ground rules

- Claim an issue before starting (comment on it) so work is not doubled.
- Sim changes need a deterministic test in `src/lib.rs`. Balance changes
  need before/after audit numbers (seeds 7 and 42 at minimum) in the PR.
- `cargo fmt` and `cargo clippy --all-targets -- -D warnings` must pass.
- Original names, art, and text only. No assets or names from other games.
- Sign commits with `git commit -s` (DCO).

Good first issues are labelled `good first issue`.
