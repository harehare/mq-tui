# Support

Thanks for using mq-tui. This guide explains where to look first and what to include when you need help.

## Before opening an issue

1. Check the installation, usage and key binding guidance in the README.
2. Press `?` or `F1` in the app to confirm the key bindings for the mode you are in.
3. Try a small Markdown file and a simple query, such as `.h`, to check whether the problem depends on a particular document or query.
4. If colours or layout look wrong, try another theme with `--theme` and check whether your terminal size changes the result.
5. Search existing issues for the same error message or behaviour.

## Reporting a problem

Open a GitHub issue and include:

- The mq-tui version, or the commit if you built it from source.
- How you installed it, for example with the install script, Cargo or a package manager.
- Your operating system, terminal emulator and shell.
- The command you ran and the steps needed to reproduce the problem.
- A small Markdown sample and the exact query, if either is relevant.
- The full error message, plus a screenshot if the problem is visual.

Please remove private document content from samples before posting them.

## Feature requests

Open a GitHub issue and describe the workflow you are trying to complete, how you handle it today, and how the proposed change would help. Examples of the Markdown input and the result you expect make requests easier to assess.

## Questions about mq

For questions about the mq query language itself, check the documentation at mqlang.org first. If the problem only happens inside mq-tui, report it in this repository.
