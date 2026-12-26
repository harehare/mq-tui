# Contributing to mq-tui

Thanks for helping improve mq-tui. This guide covers local setup, the checks to run, and opening a pull request.

## Setup

mq-tui is a Rust project. Install a current stable Rust toolchain with [rustup](https://rustup.rs/), then build from the repository root:

```bash
cargo build
```

## Checks

Before opening a pull request, please run:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Fix any formatting, clippy, or test failures. If you fix a bug, add a test that covers it where practical.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Keep each pull request focused on one change. Describe what changed and why, and link any related issue.
3. Follow the style of the surrounding code, and update the README when behaviour or key bindings change.
4. Open the pull request against `main` and be ready to respond to review comments.

## Reporting issues

Use the issue templates. Include your operating system, terminal, mq-tui version, and steps to reproduce the problem. Please remove any tokens or other secrets from logs before sharing them.

For security vulnerabilities, see [SECURITY.md](SECURITY.md) instead of opening a public issue.
