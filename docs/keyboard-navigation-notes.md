# Keyboard navigation notes

Terminal interfaces should be fully usable without a mouse and should make the current focus easy to see.

## Design checks

- Every action has a keyboard path and the help view lists it.
- Focus moves in a predictable order and never disappears after a panel closes.
- Search, filter, and edit modes show a clear mode indicator.
- Escape returns to the previous state without discarding work silently.
- Long lists support page movement as well as single step movement.

## Testing checks

Test with a small terminal, a large terminal, and content that wraps. Confirm that selected text remains readable with common colour themes and that key bindings do not clash with terminal shortcuts.

## Documentation

When a binding changes, update the help view, README examples, and release notes in the same change.
