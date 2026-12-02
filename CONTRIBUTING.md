# Contributing to Driftwall

Thanks for helping! Small, focused pull requests are easiest to review.

## Ways to help

- **New wallpapers.** The easiest way to contribute. See
  [docs/WRITING_SHADERS.md](docs/WRITING_SHADERS.md). Only submit shaders you
  wrote yourself, released under MIT.
- **Bug reports.** Include your OS version, GPU, monitor setup and logs
  (`RUST_LOG=debug`).
- **Testing on Windows**, multi-monitor setups and older Macs.
- **Roadmap items** in the README. Open an issue first for bigger changes so
  we can agree on the approach.

## Development

```bash
cargo run                                  # run the app
cargo test                                 # validate all shaders
cargo fmt --all                            # format
cargo clippy --all-targets -- -D warnings  # lint
```

CI runs the same checks on macOS and Windows for every pull request.

## Code layout

- `crates/driftwall-core`: renderer and shaders. No OS-specific code here.
- `crates/driftwall/src/platform/`: everything that differs between macOS and
  Windows. Each backend exposes the same functions (see `platform/mod.rs`).
  When you add one, add it to every backend (including `unsupported.rs`).

More in [docs/BUILDING.md](docs/BUILDING.md).

## Commit messages

Short imperative summary, e.g. `Add ocean wallpaper` or `Fix tray menu on Windows 10`.
