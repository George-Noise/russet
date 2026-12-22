# Russet

Build and run instructions for NixOS, Windows, macOS, and Web. The repo pins
its Rust toolchain (`rust-toolchain.toml`, 1.99.1) — the first cargo command
installs it automatically via rustup. Rust 1.95 or newer is required for all
targets.

## NixOS (Linux)

```bash
nix build    # build -> ./result/bin/russet
nix run      # build and start the app
nix develop  # dev shell with cargo/clippy/rustfmt + the pinned trunk
```

For quick functional checks there is a fast dev build (`nix build .#russet-dev`,
`nix run .#russet-dev`): the same source, lock file and unit tests, compiled in
the repo's fast `gates` profile (opt-level 0, no LTO) — minutes faster than the
release lane. The UI is unoptimized, so it is for poking the functionality, not
for judging the feel; plain `nix build` / `nix run` stay release. The web
(trunk) lanes are flake apps too — see the Web section below.

The built binary runs in a Wayland session and under X11 automatically (winit
tries Wayland first and falls back to X11). To force a specific backend:

```bash
WINIT_UNIX_BACKEND=x11 ./result/bin/russet
WINIT_UNIX_BACKEND=wayland ./result/bin/russet
```

`nix build` / `nix run` also work on any other Linux distribution that has Nix
installed — not only NixOS.

## Windows

Prerequisites:

- [Rust](https://rustup.rs) — the repo pins 1.99.1 (`rust-toolchain.toml`) and
  rustup installs it on the first cargo command; on Windows this means the
  `x86_64-pc-windows-msvc` host toolchain and the Visual Studio Build Tools with
  the "Desktop development with C++" workload (rustup offers to install them).

Run (development build; the first run compiles all dependencies once, after
that it starts in seconds):

```powershell
cargo run
```

Release build (slow — fat LTO; run it manually when everything is ready):

```powershell
cargo build --release
```

The finished binary is `target\release\russet.exe`.

Prebuilt Windows binaries (no setup at all) are produced by GitHub Actions:
**Actions → Windows builds → Run workflow** (`.github/workflows/windows.yml`,
a manual-dispatch lane that first runs the unit tests). With "create release"
on (the default) a prerelease carries:

- `Russet-windows-x64.zip` — 64-bit Windows 10/11 (x64 MSVC). Unzip anywhere
  and run `russet.exe`; INSTALL.txt rides inside.

The exe is unsigned (no code-signing certificate behind it), so SmartScreen
shows "Windows protected your PC" on the first launch: click **More info →
Run anyway** (it asks once per downloaded copy). The exe carries the app
icon — build.rs embeds the generated `.ico` resource on Windows release
builds.

## macOS

Prerequisites (building from source — Apple silicon and Intel alike):

- Xcode Command Line Tools: `xcode-select --install` (once — provides the
  Apple SDK and clang; rustup offers them too on the first attempt).
- [Rust](https://rustup.rs) — the repo pins 1.99.1 (`rust-toolchain.toml`)
  and rustup installs it on the first cargo command.

Run (development build; the first run compiles all dependencies once, after
that it starts in seconds):

```bash
cargo run
```

Release build (slow — fat LTO; run it manually when everything is ready):

```bash
cargo build --release
```

The finished binary is `target/release/russet`.

Prebuilt macOS binaries (no setup at all) are produced by GitHub Actions:
**Actions → macOS builds → Run workflow** (`.github/workflows/macos.yml`, a
manual-dispatch lane that first runs the unit tests natively on arm64). With
"create release" on (the default) a prerelease carries three zips:

- `Russet-macos-arm64.zip` — Apple silicon (M1/M2/M3/M4), native. Start here
  on an M-chip Mac.
- `Russet-macos-intel.zip` — Intel (x86_64); also runs on an M-chip Mac
  through Rosetta 2.
- `Russet-macos-universal.zip` — both CPU slices in one binary.

The builds are unsigned (no Apple Developer account behind them), so macOS
Gatekeeper warns on the first launch: right-click → Open, or in Terminal
`xattr -cr Russet.app`, or System Settings → Privacy & Security → Open Anyway
(macOS 15+). The INSTALL.txt inside every zip repeats all of this.

## Launch arguments (native)

The native binary (Windows, Linux, macOS) takes launch arguments; the web
build does not:

```powershell
cargo run -- --tool brush --primary FF0000 --canvas-size 1024x768
.\target\debug\russet.exe --secondary "#00FF00AA" --tool pencil --canvas-size 640x480
```

- `--primary` / `--secondary <hex>` — the color wells: `RRGGBB`, also
  `#RGB` and `RRGGBBAA`.
- `--tool <name>` — pencil, brush, eraser, eyedropper, line, shape, text.
- `--canvas-size <WxH>` — the startup canvas, 1..=4096 per side.
- `-h` / `--help` — the full list; prints and exits without a window.

Both `--flag value` and `--flag=value` work. An invalid value prints a
warning to stderr and the built-in default stays. The Nix build's binary
(`./result/bin/russet`) takes the same arguments.

## MCP build (optional, development feature)

An optional compile-time feature adds an MCP (Model Context Protocol) stdio
server so an AI agent can drive the running app (draw strokes, inspect the
history tree, undo, read the canvas) while you watch the window:

```powershell
cargo build --release --features mcp
target\release\russet.exe --mcp
```

The server speaks JSON-RPC 2.0 on stdin/stdout, one message per line — this is
what MCP hosts (Claude Desktop etc.) expect:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"demo","version":"0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

Without `--features mcp` none of it exists in the binary: no server code, no
threads, no `serde_json` in the dependency graph — the default build is
byte-for-byte the light one. With the feature compiled in, the server starts
only when run with `--mcp` or when stdin is already piped (how MCP hosts spawn
binaries); a normal terminal launch stays GUI-only.

## Web (WASM)

On NixOS (or any other Linux with Nix) skip the one-time setup entirely — the
flake builds the pinned trunk 0.22.1 itself (nixpkgs' trunk is older) and
wraps the commands as apps:

```bash
nix run .#web-serve          # trunk serve — open http://localhost:8080
nix run .#web-build          # trunk build -> ./dist (dev)
nix run .#web-build-release  # trunk build --release -> ./dist
```

(`nix run` without an attribute stays the NATIVE app — the web apps are always
explicit.) The apps run outside the nix sandbox, so trunk self-manages its
tools: the wasm-bindgen matching the repo's Cargo.lock and its pinned wasm-opt
are downloaded on first use and cached under `~/.cache/trunk`.

Manual setup (Windows, or Linux without Nix):

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.22.1
```

The trunk version is pinned: the page (`web/index.html`) passes wasm-opt flags
tuned for trunk 0.22, so a different trunk version can break the release
build. Development server:

```bash
trunk serve      # open http://localhost:8080
```

Release build:

```bash
trunk build --release
```

The static site is written to `dist/` — serve that folder with any web server,
for example `python3 -m http.server -d dist`, and open the printed URL.

## Tool icon contact sheet (dev)

The tool icons are vector drawings rasterized once per (scale, theme) change
(`src/app/tool_icons.rs`). To SEE them while adjusting one, dump a contact
sheet — every icon at the 256 px design view plus the real 24 px button size,
one PNG per icon. It is an `#[ignore]`d test: a plain `cargo test` (and the
done-gate) skips it; run it explicitly:

```bash
# into the default folder /tmp/icon_dump
cargo test --profile gates -- --ignored icons_dump

# into a folder of your choice (a leading ~ expands to HOME)
RUSSET_ICON_DUMP_DIR=~/Pictures cargo test --profile gates -- --ignored icons_dump
```

Windows PowerShell:

```powershell
$env:RUSSET_ICON_DUMP_DIR = "$HOME\Pictures"; cargo test --profile gates -- --ignored icons_dump
```

## Contributing

This repository is developed by LLM agents under the owner's direction; the
owner pushes to `master` directly. For how to file issues or contribute via
your own agent — including the one-logical-change-per-PR rule — see
[CONTRIBUTING.md](CONTRIBUTING.md).
