#!/usr/bin/env bash
# Đẩy trang tải + bộ cài mới nhất lên nhánh gh-pages (orphan, ghi đè, không phình lịch sử).
# scripts/publish-pages.sh <setup.exe> <version>
set -euo pipefail
exe="$1"; ver="$2"
tmp=$(mktemp -d)
cp -r docs/. "$tmp/"
mkdir -p "$tmp/download"
cp "$exe" "$tmp/download/LeoMultiBox-setup.exe"
size=$(stat -c %s "$exe")
printf '{"version":"%s","size":%s}\n' "$ver" "$size" > "$tmp/download/version.json"
cd "$tmp"
git init -q -b gh-pages
git add -A
git -c user.name=Leo23k -c user.email=145893578+Leo23k@users.noreply.github.com commit -q -m "Site + installer $ver"
git push -q -f "https://github.com/Leo23k/leo-multibox-launcher.git" gh-pages
cd - >/dev/null; rm -rf "$tmp"
echo "gh-pages updated to $ver"
