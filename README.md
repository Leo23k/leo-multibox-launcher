# Leo MultiBox Launcher

**[Download for Windows](https://leo23k.github.io/leo-multibox-launcher/)** · [Releases](https://github.com/Leo23k/leo-multibox-launcher/releases/latest)

Run many copies of a game or app side by side on Windows, each in its own Sandboxie-Plus sandbox
(separate data, registry and logins). Clone instances, eco mode for background instances,
app scan (Steam/Epic/GOG/Start Menu), drag & drop, CPU/RAM monitor and window layouts. English + Tiếng Việt.

---

Launcher chạy nhiều game/ứng dụng Windows song song, mỗi instance nằm trong một sandbox
Sandboxie-Plus riêng (dữ liệu, registry, tài khoản tách biệt).

- Core: Rust workspace (`crates/`) · UI: Tauri 2 + React + TypeScript (`ui/`) · DB: SQLite
- Engine: Sandboxie-Plus (cài tự động trong bộ cài NSIS)

## Phát triển

```powershell
npm install
./scripts/fetch-sandboxie.ps1   # tải installer Sandboxie-Plus chính thức để đóng gói
npm run tauri dev
```

## Build bộ cài

```powershell
npm run tauri build   # -> target/release/bundle/nsis/*-setup.exe
```

## Kiểm thử

```powershell
cargo test --workspace
cargo test -p leo-sandbox -- --ignored   # cần Sandboxie-Plus đã cài
```

## Giấy phép bên thứ ba

Sandboxie: lõi GPL v3, SandMan theo LICENSE.Plus. Chỉ phân phối lại installer chính thức, không sửa đổi.

## License

Leo MultiBox Launcher is licensed under the [GNU GPL v3.0](LICENSE).
Sandboxie-Plus is a separate project by its own authors, bundled unmodified as its official signed installer.
