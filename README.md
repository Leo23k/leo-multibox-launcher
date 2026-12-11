# Leo MultiBox Launcher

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
