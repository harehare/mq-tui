# Terminal checklist

mq-tui is a text-based user interface for the mq Markdown processor. Use this checklist when a display or key handling bug is reported.

## Record the terminal

- Terminal emulator name and version, operating system, and shell.
- Terminal size in columns and rows, and whether the problem changes after a resize.
- Colour support and the value of TERM, with any private paths removed from logs.

## Reproduce with a small file

1. Create a short Markdown file with one heading, one list, and one code block.
2. Open it in mq-tui and note the exact keys you pressed before the problem appeared.
3. Try the same steps in a larger terminal window to rule out a layout overflow.

## Check the basics

- Confirm the font can show the characters in the file, especially box drawing and wide characters.
- Check whether a tmux or screen session changes the result. 
- Exit cleanly and confirm the shell prompt and cursor are restored. If not, say which keys you used to quit.

## Reporting an issue

Include the mq-tui version, the small Markdown file, the key sequence, and a screenshot or terminal recording with private content removed.
