# Tải installer Sandboxie-Plus x64 chính thức từ GitHub release mới nhất
# vào src-tauri/resources/sandboxie và ghi manifest.json kèm SHA-256.
$ErrorActionPreference = 'Stop'
$dest = Join-Path $PSScriptRoot '..\src-tauri\resources\sandboxie'
$rel = Invoke-RestMethod 'https://api.github.com/repos/sandboxie-plus/Sandboxie/releases/latest' `
    -Headers @{ 'User-Agent' = 'leo-multibox-build' }
$asset = $rel.assets | Where-Object { $_.name -match '^Sandboxie-Plus-x64-v[\d.]+\.exe$' } | Select-Object -First 1
if (-not $asset) { throw "Không tìm thấy installer x64 trong release $($rel.tag_name)" }

# Tên cố định để NSIS hook (src-tauri/windows/hooks.nsh) tìm được.
$name = 'SandboxiePlus-setup.exe'
$file = Join-Path $dest $name
Write-Host "Tải $($asset.name) ($([math]::Round($asset.size / 1MB, 1)) MB) ..."
Invoke-WebRequest $asset.browser_download_url -OutFile $file -Headers @{ 'User-Agent' = 'leo-multibox-build' }

$sig = Get-AuthenticodeSignature $file
if ($sig.Status -ne 'Valid') { Remove-Item $file; throw "Chữ ký số không hợp lệ: $($sig.Status)" }
Write-Host "Chữ ký: $($sig.SignerCertificate.Subject)"

$hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
[ordered]@{ file = $name; version = $rel.tag_name.TrimStart('v'); sha256 = $hash } |
    ConvertTo-Json | Set-Content (Join-Path $dest 'manifest.json') -Encoding utf8
Write-Host "Xong: $($asset.name) sha256=$hash"
