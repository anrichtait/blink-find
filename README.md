# blink-find

[![Crates.io](https://img.shields.io/crates/v/blink-find.svg)](https://crates.io/crates/blink-find)
[![Downloads](https://img.shields.io/crates/d/blink-find.svg)](https://crates.io/crates/blink-find)
[![Docs.rs](https://docs.rs/blink-find/badge.svg)](https://docs.rs/blink-find)
[![GitHub stars](https://img.shields.io/github/stars/yourusername/blink-find?style=flat-square)](https://github.com/yourusername/blink-find/stargazers)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)

> A fast, fuzzy search CLI tool for files and strings.
> Find what you're looking for in a blink.

## Features

* Interactive fuzzy file search
* Project-aware navigation
* Configurable options via `~/.config/blink-find/config.toml`
* Easy editor integration and scripting-friendly output

---

## Quick start

```bash
# If blink-find is published on crates.io (recommended once released)
cargo install --locked blink-find

# Global interactive file search
blink-find gf

# Help
blink-find --help
blink-find gf --help
```

---

## Prerequisites

`blink-find` is a thin, opinionated wrapper that leverages these fast CLI tools:

* `fd` — fast file discovery
* `fzf` — interactive fuzzy finder
* `ripgrep` (`rg`) — fast content search

Install the prerequisites with your platform package manager:

**Arch**

```bash
sudo pacman -S fd fzf ripgrep
```

**Ubuntu / Debian**

```bash
# fd is named fd-find on Debian/Ubuntu; optionally symlink to `fd`
sudo apt update
sudo apt install fd-find fzf ripgrep
# if fd installed as fd-find, you can symlink:
# sudo ln -s $(which fdfind) /usr/local/bin/fd
```

**Nix**

```bash
# legacy
nix-env -iA nixpkgs.fd nixpkgs.fzf nixpkgs.ripgrep

# or with nix profile (Nix 2.4+)
nix profile install nixpkgs#fd nixpkgs#fzf nixpkgs#ripgrep
```

**Homebrew (macOS / Linux)**

```bash
brew install fd fzf ripgrep
```


## Blink Installation

Currently the easiest way to install is to build from source. Once blink-find is published to crates.io and package taps are created, `cargo install` and OS package manager installs will be recommended.

### From source (recommended for now)

```bash
git clone https://github.com/yourusername/blink-find.git
cd blink-find
cargo build --release
sudo cp target/release/blink-find /usr/local/bin/
```

### (Future) Package manager installs

Packaging for Arch (AUR), Homebrew, Nix, and Debian/Ubuntu is planned. Once those are available, you’ll be able to install blink-find via your platform’s package manager. TODO: create AUR PKGBUILD, Homebrew tap, Nix flake, and Debian package.


## Configuration

Create a user config from the example (the example contains all options.) Review and forget it if defaults work for you;

```bash
cp examples/config.toml ~/.config/blink-find/config.toml
```

## Commands & status

| Command | Description           |     Status    |
| ------- | --------------------- | :-----------: |
| `gf`    | Global file search    | ✅ implemented |
| `gp`    | Global project search |   ⚒️ planned  |
| `gs`    | Global string search  |   ⚒️ planned  |
| `pf`    | Project file search   |   ⚒️ planned  |
| `ps`    | Project string search |   ⚒️ planned  |


## License

This project is intended to be released under the MIT license. Add a `LICENSE` file at the repository root with the MIT text and set in `Cargo.toml`:

```toml
license = "MIT"
license-file = "LICENSE"
```

If you want, I can generate the exact `LICENSE` contents and a commit message for you.


## Acknowledgements

Built with Rust. `blink-find` integrates `fd`, `fzf`, and `ripgrep` to provide a fast, composable search UX.

