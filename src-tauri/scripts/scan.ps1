# Quét app/game đã cài. Chỉ đọc. Xuất JSON: [{name, exe, args, workDir, source, icon}]
# Chế độ 1 shortcut: $env:LEO_PATH = đường dẫn .lnk
$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Drawing
$shell = New-Object -ComObject WScript.Shell
$junk = '(?i)(unins|uninst|setup|install|update|updater|crash|report|helper|redist|vcredist|dxsetup|elevate|cleanup|repair|diagnos|benchmark|launcherpatcher|ue4prereq|dotnet|depends)'
$items = New-Object System.Collections.ArrayList
$seen = @{}
$names = @{}
function Add-Item($name, $exe, $arguments, $wd, $source) {
  if (-not $exe) { return }
  $exe = [Environment]::ExpandEnvironmentVariables($exe.Trim('"').Trim())
  if ($exe -notmatch '(?i)\.exe$' -or -not (Test-Path -LiteralPath $exe -PathType Leaf)) { return }
  if ([IO.Path]::GetFileNameWithoutExtension($exe) -match $junk) { return }
  if ($exe -match '(?i)\\Windows\\') { return }
  if ($exe -match '(?i)\\(update|updates|temp|tmp|patch)\\[^\\]+$') { return }
  $k = $exe.ToLowerInvariant()
  if ($seen.ContainsKey($k)) { return }
  $seen[$k] = 1
  if (-not $name) { $name = [IO.Path]::GetFileNameWithoutExtension($exe) }
  $nk = $name.Trim().ToLowerInvariant()
  if ($source -eq 'Installed' -and $names.ContainsKey($nk)) { return }
  $names[$nk] = 1
  [void]$items.Add([ordered]@{ name = $name.Trim(); exe = $exe; args = $arguments; workDir = $wd; source = $source })
}
function Read-Lnk($p) {
  $l = $shell.CreateShortcut($p)
  return @{ exe = $l.TargetPath; args = $l.Arguments; wd = $l.WorkingDirectory; name = [IO.Path]::GetFileNameWithoutExtension($p) }
}
function Find-MainExe($dir) {
  if (-not (Test-Path -LiteralPath $dir)) { return $null }
  Get-ChildItem -LiteralPath $dir -Filter *.exe -Recurse -Depth 2 -File |
    Where-Object { $_.BaseName -notmatch $junk } |
    Sort-Object Length -Descending | Select-Object -First 1 -ExpandProperty FullName
}

if ($env:LEO_PATH) {
  $p = $env:LEO_PATH
  if ($p -match '(?i)\.lnk$') { $s = Read-Lnk $p; Add-Item $s.name $s.exe $s.args $s.wd 'shortcut' }
  elseif ($p -match '(?i)\.url$') {
    $c = Get-Content -LiteralPath $p -Raw
    if ($c -match '(?im)^IconFile=(.+\.exe)\s*$') { Add-Item ([IO.Path]::GetFileNameWithoutExtension($p)) $Matches[1] $null $null 'shortcut' }
  }
  else { Add-Item $null $p $null $null 'file' }
} else {
  # Steam
  $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam').SteamPath
  if ($steam) {
    $libs = @($steam)
    $vdf = Join-Path $steam 'steamapps\libraryfolders.vdf'
    if (Test-Path $vdf) { $libs += (Select-String -Path $vdf -Pattern '"path"\s+"([^"]+)"' -AllMatches).Matches | ForEach-Object { $_.Groups[1].Value -replace '\\\\','\' } }
    foreach ($lib in ($libs | Select-Object -Unique)) {
      Get-ChildItem (Join-Path $lib 'steamapps\appmanifest_*.acf') | ForEach-Object {
        $t = Get-Content -LiteralPath $_.FullName -Raw
        if ($t -match '"name"\s+"([^"]+)"') { $n = $Matches[1] } else { return }
        if ($t -match '"installdir"\s+"([^"]+)"') { $d = Join-Path $lib ('steamapps\common\' + $Matches[1]) } else { return }
        if ($n -match '(?i)(redistributable|steamworks|proton)') { return }
        Add-Item $n (Find-MainExe $d) $null $null 'Steam'
      }
    }
  }
  # Epic
  Get-ChildItem 'C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item' | ForEach-Object {
    $j = Get-Content -LiteralPath $_.FullName -Raw | ConvertFrom-Json
    if ($j.InstallLocation -and $j.LaunchExecutable) { Add-Item $j.DisplayName (Join-Path $j.InstallLocation $j.LaunchExecutable) $null $null 'Epic' }
  }
  # GOG
  Get-ChildItem 'HKLM:\SOFTWARE\WOW6432Node\GOG.com\Games' | ForEach-Object {
    $g = Get-ItemProperty $_.PSPath
    Add-Item $g.gameName $g.exe $g.launchParam $g.workingDir 'GOG'
  }
  # Start Menu
  $menus = @("$env:ProgramData\Microsoft\Windows\Start Menu\Programs", "$env:APPDATA\Microsoft\Windows\Start Menu\Programs")
  foreach ($m in $menus) {
    Get-ChildItem -LiteralPath $m -Filter *.lnk -Recurse -File | ForEach-Object {
      $s = Read-Lnk $_.FullName; Add-Item $s.name $s.exe $s.args $s.wd 'Start Menu'
    }
  }
  # Desktop
  foreach ($d in @([Environment]::GetFolderPath('Desktop'), "$env:PUBLIC\Desktop")) {
    Get-ChildItem -LiteralPath $d -Filter *.lnk -File | ForEach-Object {
      $s = Read-Lnk $_.FullName; Add-Item $s.name $s.exe $s.args $s.wd 'Desktop'
    }
  }
  # Registry: chương trình đã cài
  $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
  Get-ItemProperty $keys | Where-Object { $_.DisplayName -and -not $_.SystemComponent -and -not $_.ParentKeyName } | ForEach-Object {
    $exe = $null
    if ($_.DisplayIcon) { $exe = ($_.DisplayIcon -split ',')[0] }
    if ((-not $exe -or $exe -notmatch '(?i)\.exe"?$' -or ([IO.Path]::GetFileName($exe.Trim('"')) -match $junk)) -and $_.InstallLocation) { $exe = Find-MainExe $_.InstallLocation }
    Add-Item $_.DisplayName $exe $null $null 'Installed'
  }
}

foreach ($it in $items) {
  try {
    $i = [System.Drawing.Icon]::ExtractAssociatedIcon($it.exe)
    $b = New-Object System.Drawing.Bitmap $i.ToBitmap(), 32, 32
    $ms = New-Object IO.MemoryStream
    $b.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $it.icon = 'data:image/png;base64,' + [Convert]::ToBase64String($ms.ToArray())
  } catch { $it.icon = $null }
}
ConvertTo-Json -InputObject @($items | Sort-Object { $_.name }) -Depth 3 -Compress
