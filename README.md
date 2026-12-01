# iShell

An interactive Unix shell and alternate-screen TUI built in Rust (2024 edition) with structured table output for directory listings.

---

## Features

- **Alternate-Screen TUI (`src/ui.rs`)**: Built with `ratatui` and `crossterm` for a scrollable command output viewport (`Up`/`Down`, `PageUp`/`PageDown`, `Home`/`End`) and interactive prompt.
- **Structured Directory Tables (`src/main.rs`)**:
  - `ls`: Renders files and directories in a structured `tabled` table.
  - `ls -a`: Includes hidden entries.
  - `ls -l`: Displays Name, Type, Symlink Target, Read-Only flag, POSIX Mode (`rwxrwxrwx`), Link Count, Inode, User, Group, and Size.
- **Built-in Commands & External Execution**: Supports `cd`, `mkdir`, `rmdir`, `clear`, `exit`, and delegates any other command to `std::process::Command`, capturing both `stdout` and `stderr`.
- **ANSI Escape Stripping**: Sanitizes ANSI color sequences with regex before rendering into the TUI buffer.

---

## Project Structure

```text
iShell/
├── Cargo.toml     # Rust 2024 edition manifest & dependencies
├── Cargo.lock     # Locked dependency graph
└── src/
    ├── main.rs    # Command loop, built-ins, Unix metadata & tabled output
    └── ui.rs      # Ratatui alternate-screen TUI renderer & scroll state
```

---

## Tech Stack

- **Language**: Rust (2024 edition)
- **TUI & Terminal**: `ratatui`, `crossterm`, `reedline`, `strip-ansi-escapes`
- **Tables & Formatting**: `tabled`, `nu-table`, `prettytable`, `colored`, `owo-colors`
- **System / Unix**: `users`, `dirs`, `walkdir`, `regex`, `shell-words`

---

## Getting Started

### Prerequisites
- Rust toolchain (`cargo` & `rustc` supporting Rust 2024 edition)

### Build & Run
```bash
cargo run
```
