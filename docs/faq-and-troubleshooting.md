# FAQ and troubleshooting

Common questions for mq-tui, the text based user interface for the mq Markdown processor.

## FAQ

### What is mq-tui for?

It provides an interactive terminal interface for working with mq, the Markdown processor, so queries and results can be explored without leaving the terminal.

### How do I install or run it?

Follow the installation options in the README for your platform, or build from source with Cargo if you are testing a local checkout.

### Which terminal works best?

Use a current terminal with good Unicode and colour support. If borders, symbols or colours look wrong, try another terminal before reporting a rendering bug.

### Does mq-tui change my Markdown files?

Treat any save or export action as a file change and keep a copy of important documents while learning the interface. Check the README for the exact behaviour of the version you use.

## Troubleshooting

### The interface does not start

Confirm the binary is on your path or run it from the build output folder. Include the operating system, terminal, command and first error message in a report.

### Keys do not behave as expected

Check whether the terminal, tmux, screen or a shell plugin is capturing the key first. Test in a plain terminal window and note the key binding involved.

### Text or borders render incorrectly

Check terminal width, font support for box drawing characters, locale settings and colour depth. A screenshot with the terminal name helps separate font issues from layout issues.

### A query returns no results

Test the same Markdown and query with mq outside the interface if possible. Reduce the document to the smallest example that still fails and include both the input and expected output.

### Building from source fails

Update Rust with rustup, clean only the local build artefacts if needed, and read the first compiler error. Include the Rust version and target platform in an issue.

## Reporting a problem

Include the mq-tui version or commit, operating system, terminal, command used, minimal Markdown sample, steps to reproduce, expected behaviour and actual behaviour.
