# csvmiru

Lightweight GUI CSV viewer (read-only) built with Rust + egui.

## Goals (MVP)

- Fast startup
- View-only (no editing)
- Vim-like navigation + command line
- Search is highlight-based (not filtering)

## Build & Run

```sh
cargo run -- path/to/file.csv
```

Or run without args and click `Open CSV...`.

### Running from a built binary

This app loads bundled fonts from `assets/` at startup.

- Recommended (dev): run from the repository root.
- If you run a standalone binary, place `assets/` next to the executable (same folder).

## Key Bindings

### NORMAL

- `j` / `k`: move row cursor down/up
- `h` / `l`: horizontal scroll (move leftmost visible column)
- `gg` / `G`: jump to first / last row
- `0` / `$`: jump to first / last column (horizontal)
- `n` / `N`: jump to next / previous search match

### COMMAND

Press `:` to enter COMMAND (press `Esc` to cancel).

- `:<number>`: jump to row (1-based), e.g. `:12`
- `:w<number>`: set leftmost visible column (1-based), e.g. `:w9`
- `:w$`: jump to last column
- `:/query`: search (case-insensitive substring match) and highlight
- `:nohl`: clear highlights (also clears the search query)

## Notes

- CSV is treated as UTF-8.
- CSV is assumed to have headers.
- Currently, the full CSV is loaded into memory (MVP).
- Only visible rows are rendered (virtual vertical scrolling).

## Encoding (Future)

Currently, only UTF-8 CSV is supported. Non-UTF-8 CSV (e.g. Shift_JIS / CP932) will fail with an
"invalid utf-8" parse error.

Planned: add optional encoding support (auto-fallback or explicit selection).

## Troubleshooting

- If Japanese text is shown as squares (□): make sure the bundled fonts are found (see "Running from a built binary").
- If a CSV fails to load: check the red error message shown in the UI.

## Fonts & Licenses

This project bundles fonts under `assets/fonts/`.

- Zed Mono (SIL Open Font License v1.1): `assets/licenses/zed-mono-OFL.txt`
- Noto Sans JP (SIL Open Font License v1.1): `assets/licenses/noto-sans-jp-OFL.txt`

## License

The source code of csvmiru is licensed under the MIT License. See `LICENSE`.

Note: Bundled fonts under `assets/fonts/` are licensed separately (see "Fonts & Licenses").
