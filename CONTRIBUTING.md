# Contributing to mq-tui

Thanks for helping with mq-tui.

## Before you start

- Check the open issues and pull requests so that you do not duplicate work.
- For a larger feature or a change to keyboard shortcuts, open an issue first and describe the proposed behaviour.
- Keep each pull request focused on one change.

## Set up

You need a Rust toolchain. Build and run the terminal interface with:

```bash
cargo run
```

To try it against a Markdown file:

```bash
cargo run -- README.md
```

## Make your change

- Add or update tests in `tests/` for behaviour you change.
- Update the README when a shortcut, command line option or configuration key changes.
- Include a screenshot or a short terminal recording in the pull request when the interface changes.

## Before you open a pull request

Format, lint and test the project:

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```

In the pull request, explain what changed, why, and how you tested it.
