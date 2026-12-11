# Leo MultiBox Launcher

**[Download for Windows](https://leo23k.github.io/leo-multibox-launcher/)** · [Releases](https://github.com/Leo23k/leo-multibox-launcher/releases/latest)

Run many copies of a game or app side by side on Windows, each in its own Sandboxie-Plus sandbox
(separate data, registry and logins).

## Features

- **Multi-instance** — launch or stop every instance with one click
- **Clone instance** — copy a logged-in instance (same device identity) to run several characters of one account
- **Eco mode** — low CPU/memory priority and EcoQoS for background instances, optional RAM trimming
- **Find installed apps** — scan Steam, Epic, GOG and the Start Menu, or drag & drop an `.exe`/shortcut
- **Monitor** — live CPU/RAM per instance, disk usage and cleanup
- **Window manager** — grid, columns and cascade layouts
- **Auto-update** and **English / Tiếng Việt** UI

## Tech stack

- Core: Rust workspace (`crates/`) · UI: Tauri 2 + React + TypeScript (`ui/`) · DB: SQLite
- Engine: Sandboxie-Plus (installed automatically by the NSIS installer)

## Development

```powershell
npm install
./scripts/fetch-sandboxie.ps1   # download the official Sandboxie-Plus installer for bundling
npm run tauri dev
```

## Build the installer

```powershell
npm run tauri build   # -> target/release/bundle/nsis/*-setup.exe
```

Release builds sign update packages with the key in `TAURI_SIGNING_PRIVATE_KEY`.

## Tests

```powershell
cargo test --workspace
cargo test -p leo-sandbox -- --ignored   # requires Sandboxie-Plus installed
```

## License

Leo MultiBox Launcher is licensed under the [GNU GPL v3.0](LICENSE).

Sandboxie-Plus is a separate project by its own authors (core under GPL v3, SandMan under LICENSE.Plus).
Only its official signed installer is redistributed, unmodified.
