<p align="center">
  <img src="assets/icon/mustardlist-icon.png" alt="Mustardlist logo" width="160">
</p>

<h1 align="center">Mustardlist</h1>

Mustardlist is a native, offline-first desktop todo application inspired by the early Wunderlist interface. It uses Rust for the entire application, eframe/egui for the interface, and a bundled SQLite database for durable local storage.

## Download

[Download the latest Mustardlist release](https://github.com/jonbuster/mustardlist/releases/latest)

The current release is available for Apple Silicon Macs.

## Screenshots

![Mustardlist inbox](docs/mustardlist-inbox.png)

![Mustardlist background picker](docs/mustardlist-background-picker.png)

## Features

- Compact two-column desktop design with custom-painted egui controls and a bundled canal-city background
- Inbox, Starred, Today, Completed, and custom lists
- Add, complete, star, edit, search, and delete tasks
- Due-date presets, notes, and subtasks in an optional detail drawer
- Create, rename, and delete custom lists
- Single local account with an Argon2-hashed password lock, lock now, and password change
- Automatic local persistence with SQLite migrations and foreign-key integrity
- No cloud accounts, synchronization, telemetry, remote assets, or runtime internet access

## Run

Install a current stable Rust toolchain, then run:

```sh
cargo run
```

The first launch creates representative sample data. Application data is stored in the operating system's standard local application-data directory:

- macOS: `~/Library/Application Support/com.Mustardlist.Mustardlist/`
- Windows: `%LOCALAPPDATA%\Mustardlist\Mustardlist\data\`
- Linux: `$XDG_DATA_HOME/mustardlist/` or `~/.local/share/mustardlist/`

An `OFFLINE` indicator at the bottom of the sidebar confirms that the application is using its local store.

## Keyboard

- `Enter` in the quick-add field: add a task
- `Ctrl/Cmd + F`: show and focus local search
- `Escape`: close task details or search

## Development checks

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

The project intentionally uses `rusqlite`'s `bundled` feature so installed builds do not depend on a system SQLite library.

## License

Mustardlist is available under the [MIT License](LICENSE).
