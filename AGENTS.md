# Rustpad++ contributor guide

Keep a single Rust binary crate. Read the affected commands, state, views and tests first. Preserve existing work and check the working tree before editing. Use the pinned toolchain, Cargo.lock and the platform dependencies in the CI workflow.

## Layout

| Path | Responsibility |
| --- | --- |
| src/main.rs and src/app | Arguments, startup, session loading and windows |
| src/foundation | Preferences, platform paths, catalogs and persistence |
| src/editor | Text transformations, encodings, search and analysis |
| src/state | Commands, document state and asynchronous work |
| src/ui | Widgets, menus and dialog layouts |
| src/updates | Release checks, verification and installation |
| assets and locales | Embedded resources, language data and interface text |
| tests | Unit and headless GPUI tests |
| packaging | Platform installers and distributions |

## Rust conventions

- Use English names and code without comments. Use descriptive names and short functions. Keep Rust files below 300 lines and group related modules by feature.
- Reuse GPUI Kit components and existing dependencies. Keep one implementation for a command across menu, toolbar, keyboard and context menu.
- Follow Cargo.toml and clippy.toml. Avoid unsafe code and propagate errors with context. Keep blocking work off the UI thread. Verify asynchronous results against the original document and request.
- Keep drafts safe. Use a temporary directory for file and session tests. Preserve external edits. Keep credentials, user data and machine paths out of fixtures and logs.
- Keep defaults, serialized settings, UI and schema in sync. Run `just write-config-schema` after changing the settings model.
- Add tests under tests and register modules in tests/mod.rs. Exercise commands through headless GPUI when possible. Inspect changed screens and verify keyboard focus and cancellation.

## Verification

Run `cargo fmt --check`, `cargo clippy --locked --all-targets --no-deps -- -D warnings`, `cargo test --locked` and `git diff --check`. Also run `cargo deny check` and `cargo shear` after dependency changes.

Review tracked and untracked files separately. Keep generated application binaries, test captures and private work out of Git. Leave commits, tags and releases to the user unless requested.
