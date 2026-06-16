<p align="center">
  <img src="cover.png" alt="weigh — Know what your project weighs" width="100%">
</p>

<h1 align="center">weigh</h1>
<p align="center">
  <strong>A developer-friendly disk usage analyzer — know what your project weighs</strong>
</p>

<p align="center">
  <a href="#features">Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#usage">Usage</a> •
  <a href="#examples">Examples</a> •
  <a href="#output-formats">Output Formats</a> •
  <a href="#development">Development</a> •
  <a href="#license">License</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/language-Rust-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License">
  <img src="https://img.shields.io/badge/version-0.1.0-green.svg" alt="v0.1.0">
  <img src="https://img.shields.io/badge/platform-macOS%20|%20Linux%20|%20Windows-lightgrey.svg" alt="Cross-platform">
</p>

---

**weigh** is a fast, parallel, developer-aware disk usage analyzer for your projects. Unlike generic tools like `du`, weigh understands package manager directories (`node_modules`, `.venv`, `target`, `vendor`, `.git`, and more) and can highlight or sort them. It's built in Rust for maximum speed and reliability.

## Features

- 🚀 **Blazing fast** — parallel scanning with Rayon
- 📊 **Color-coded output** — severity-based highlighting (red > 1GB, yellow > 100MB, etc.)
- 📦 **Package-manager aware** — detects `node_modules`, `.venv`, `target`, `vendor`, `.git`, and more
- 🔍 **Depth control** — `--depth N` to limit recursion
- 📋 **JSON output** — `--json` for machine-readable results
- 🎯 **Threshold filtering** — `--threshold 10MB` to show only big items
- 🔤 **Sort options** — by size, name, or file count
- 🎨 **Dev mode** — `--dev-mode` to surface package-manager directories first
- 🎭 **No-color mode** — `--no-color` for CI pipelines
- 🧵 **Cross-platform** — macOS, Linux, Windows

## Installation

### Using Cargo (recommended)

```bash
cargo install weigh
```

### From source

```bash
git clone https://github.com/AFS-Agentics/weigh.git
cd weigh
cargo install --path .
```

### Pre-built binaries

Download the latest release for your platform from the [Releases page](https://github.com/AFS-Agentics/weigh/releases).

## Usage

```bash
weigh [OPTIONS] [PATH]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `PATH` | Directory to scan (default: current directory) |

### Options

| Option | Description |
|--------|-------------|
| `--depth N` | Maximum recursion depth (0 = current dir only) |
| `--json` | Output as JSON |
| `--threshold <SIZE>` | Only show entries above this size (e.g., `10MB`, `1.5GB`) |
| `--sort <FIELD>` | Sort by `name`, `size` (default), or `count` |
| `--dev-mode` | Show package-manager directories first |
| `--no-color` | Disable colored output |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

## Examples

### Basic scan

```bash
$ weigh
Total: 52.86 KiB across all items
────────────────────────────────────────────────────────────────────────────────
SIZE          HUMAN      FILES        %  PATH
────────────────────────────────────────────────────────────────────────────────
 27237    26.60 KiB          4    50.3%  ██████████░░░░░░░░░░ src
 20048    19.58 KiB          1    37.0%  ███████░░░░░░░░░░░░░ Cargo.lock
  4504     4.40 KiB          1     8.3%  ██░░░░░░░░░░░░░░░░░░ tests
  1876     1.83 KiB          2     3.5%  █░░░░░░░░░░░░░░░░░░░ target
   468        468 B          1     0.9%  ░░░░░░░░░░░░░░░░░░░░ Cargo.toml
```

### Limit depth

```bash
$ weigh --depth 1
```

### Scan a specific directory

```bash
$ weigh ~/projects/my-app
```

### JSON output

```bash
$ weigh --json ~/project | jq '.entries[] | {path, human_size, percentage}'
```

### Threshold filtering

```bash
$ weigh --threshold 100MB /home
```

### Dev mode (package-manager dirs first)

```bash
$ weigh --dev-mode
```

### Sort by file count

```bash
$ weigh --sort count
```

## Output Formats

### Table (default)

Color-coded with proportional size bars:

```
SIZE          HUMAN      FILES        %  PATH
────────────────────────────────────────────────────────────────────────────────
236202547   225.26 MiB       2406  ...   ████████████████████ target
 26942    26.31 KiB          4   ...   ████████████████████ src
```

### JSON

Machine-readable output suitable for piping to `jq` or other tools:

```json
{
  "entries": [
    {
      "path": "target",
      "size": 236202547,
      "human_size": "225.26 MiB",
      "file_count": 2406,
      "percentage": 99.978,
      "is_package_manager_dir": true
    }
  ],
  "total_entries": 5
}
```

## Development

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))

### Build

```bash
git clone https://github.com/AFS-Agentics/weigh.git
cd weigh
cargo build --release
```

### Test

```bash
cargo test
```

### Run linter

```bash
cargo clippy -- -D warnings
```

## Project Structure

```
weigh/
├── Cargo.toml          # Package manifest
├── src/
│   ├── main.rs         # CLI entrypoint
│   ├── types.rs         # Data types & CLI args
│   ├── scanner.rs       # Directory walking & size computation
│   └── output.rs        # Formatting & display
├── tests/
│   └── integration_test.rs
├── cover.png           # Project cover image
└── README.md           # This file
```

## License

MIT — see [LICENSE](LICENSE) for details.

---

<p align="center">
  Built with ❤️ by <strong>AFS Agentics</strong>
</p>
