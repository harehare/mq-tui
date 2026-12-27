# Contributing to mq-tui

Thank you for your interest in contributing to mq-tui! This document provides guidelines for contributing to the project.

## Getting Started

Before contributing, please:

1. Read the [README.md](README.md) to understand the features and key bindings
2. Browse existing [issues](https://github.com/harehare/mq-tui/issues) to see what's already being worked on
3. Look at recent [pull requests](https://github.com/harehare/mq-tui/pulls) to understand the contribution process

mq-tui is the terminal UI for [mq](https://github.com/harehare/mq). Changes to the query language, builtins, or Markdown parsing belong in the mq repository.

## Development Setup

### Prerequisites

- A recent stable Rust toolchain
- Git

### Setting up the Development Environment

1. Fork the repository on GitHub
2. Clone your fork locally:

   ```bash
   git clone https://github.com/YOUR_USERNAME/mq-tui.git
   cd mq-tui
   ```

3. Build the project and run the tests:

   ```bash
   cargo build
   cargo test
   ```

4. Run the TUI locally:

   ```bash
   cargo run -- README.md

   # Multiple files open as tabs
   cargo run -- README.md assets/demo.md
   ```

## Code Style and Standards

- **Formatting**: Format code with `cargo fmt`
- **Linting**: Code must pass `cargo clippy --all-targets` without warnings
- **Error Handling**: Use the `miette` crate and provide user-friendly error messages
- **No Panics**: Avoid panics whenever possible; return appropriate `Result` types instead
- **Dependencies**: Keep dependencies minimal

## Testing

- Add tests for new features and bug fixes
- Place integration tests in the `tests/` directory, unit tests alongside implementation
- For UI changes, also check the result in a real terminal, including a small window

## Submitting Changes

1. **Run the checks**: `cargo fmt --check`, `cargo clippy --all-targets`, and `cargo test`
2. **Update the README**: Reflect any change to key bindings, command line options, or configuration keys
3. **Follow commit conventions**: Use conventional commits, e.g. `feat: ...` or `fix(watcher): ...`
4. **Keep it focused**: One change per pull request, with a link to the related issue if there is one
5. **Show UI changes**: Include a screenshot or a short terminal recording

## Documentation

Fixes to existing documentation (typos, broken links, incorrect examples) are welcome as direct pull requests.

Before adding a new page or file, please open an issue first so we can agree on whether it is needed. If an open issue already covers it, you can go straight to a pull request.

Run the commands and queries you add or change and make sure they work as described.

## Bug Reports

Please open an [issue](https://github.com/harehare/mq-tui/issues/new) and include:

1. A detailed description of the issue
2. Steps to reproduce the problem, including the keys you pressed
3. Expected behavior vs. actual behavior
4. A small Markdown file and `mq` query that reproduce the issue, if relevant
5. Your environment details (OS, terminal emulator, tmux or similar if used, mq-tui version)

## Feature Requests

Please open an [issue](https://github.com/harehare/mq-tui/issues/new) and include:

1. A clear description of the use case
2. The proposed behavior, including any key bindings or options
3. How it relates to existing features

## License

This project is licensed under the MIT License. By contributing, you agree that your contributions will be licensed under the same license.

Thank you for contributing to mq-tui! 🚀
