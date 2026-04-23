# emojis-menu

A fast, keyboard-driven emoji picker for the Linux command line, written in Rust.

Type `emoji` in any terminal. A full-screen menu opens with every Unicode emoji grouped by category. Scroll to browse, or type to fuzzy-search across names and keywords. Enter picks an emoji — and because picks accumulate, you can string several together into one clipboard paste before closing the menu.

## Status

Pre-alpha — no code yet. The core interaction model is settled; a handful of smaller UX questions remain. See [Open questions](#open-questions).

## How it works

### Layout and navigation

- **Command**: `emoji` (the binary name; `emojis-menu` is the crate/repo name).
- **Screen**: Full-screen TUI. Emoji are grouped by Unicode category (Smileys & Emotion, People & Body, Animals & Nature, Food & Drink, Travel & Places, Activities, Objects, Symbols, Flags), with a pinned **Recent** section at the top showing recently-used emoji.
- **Navigation**: Arrow keys scroll the list; PgUp/PgDn jump by category.
- **Search**: Start typing to filter by name, shortcode, and keyword. Category headers collapse while a query is active and reappear when you clear it.
- **Cancel**: Esc or Ctrl-C closes the menu.

### Multi-pick and the buffer

- Pressing Enter appends the highlighted emoji to an in-memory **buffer** and writes the entire buffer to the clipboard.
- Pick several emoji in a row and your clipboard ends up with all of them concatenated (e.g. `👍🎉🔥`). Close the menu whenever you're done — the clipboard already has your selections.
- The buffer **expires after 30 s of inactivity**. After that, the next pick starts a fresh buffer (your existing clipboard contents aren't erased until you pick again).
- The buffer is per-session. Closing and reopening `emoji` always starts fresh; the 30 s timeout only applies within a single run.
- Each pick writes the buffer to the clipboard unconditionally. If another app has changed the clipboard mid-session, that content will be overwritten on the next pick — users who are stringing emojis together shouldn't copy other things in between.
- Clipboard is handled via the [`arboard`](https://crates.io/crates/arboard) crate, which works on both X11 and Wayland.

### Variants

- Emoji with skin-tone or ZWJ variants show as a single base entry by default.
- A key (proposed: Tab or →) **expands** the current row into a sub-picker listing every variant; the same key collapses it.

### History

- Recently-picked emoji are persisted under `$XDG_DATA_HOME/emojis-menu/` and surfaced in the pinned **Recent** section on next launch.

## Installation

Not yet published. Once a first release is cut:

```sh
cargo install emojis-menu
```

The installed binary is `emoji`.

## Open questions

Smaller decisions still outstanding:

1. **Variant expand key.** Tab, →, or a dedicated key like `v`?
2. **History size and ordering.** How many recent emoji to keep (32? 64?) and ordered by recency or frequency?
3. **Data source.** Use the [`emojis`](https://crates.io/crates/emojis) crate for built-in data, or bundle a CLDR snapshot for full control over keywords and ordering?
4. **Keybindings.** Arrows only, or arrows + vim-style `j`/`k`/`gg`/`G`?
5. **Distribution.** Is `cargo install` enough for 1.0, or should AUR / `.deb` / Nix / static release binaries block the release?

## License

MIT — see [LICENSE](LICENSE).
