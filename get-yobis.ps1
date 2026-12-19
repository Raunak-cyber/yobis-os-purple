# Download, join, verify and (for WSL) install the latest YOBIS OS Purple release.
#   irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 | iex
# For the ISO instead:  $env:YOBIS_TYPE='iso'; irm .../get-yobis.ps1 | iex
$ErrorActionPreference = 'Stop'
$Type = if ($env:YOBIS_TYPE) { $env:YOBIS_TYPE } else { 'wsl' }
# use the drive with the most free space, never a nearly full C:
$drive = Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Free } | Sort-Object Free -Descending | Select-Object -First 1
if ($drive.Free -lt 15GB) { throw "Need at least 15 GB free on one drive (most free: $($drive.Name): $([math]::Round($drive.Free/1GB,1)) GB)" }
$Dest = Join-Path "$($drive.Name):\" 'YOBIS-download'
New-Item -ItemType Directory -Force $Dest | Out-Null
Write-Host "Using $Dest" -ForegroundColor Magenta
$rel = (Invoke-RestMethod 'https://api.github.com/repos/Raunak-cyber/yobis-os-purple/releases?per_page=1')[0]
$assets = $rel.assets | Where-Object { $_.name -eq 'SHA256SUMS' -or $_.name -match "\.$Type(\.part\d+)?$" }
if (-not ($assets | Where-Object name -ne 'SHA256SUMS')) { throw "No $Type file in release $($rel.tag_name)" }
foreach ($a in $assets) {
  $out = Join-Path $Dest $a.name
  if ((Test-Path $out) -and (Get-Item $out).Length -eq $a.size) { continue }
  Write-Host "Downloading $($a.name) ($([math]::Round($a.size/1MB)) MB)"
  Start-BitsTransfer -Source $a.browser_download_url -Destination $out
}
$parts = Get-ChildItem $Dest -Filter "*.$Type.part*" | Sort-Object Name
$file = Get-ChildItem $Dest -Filter "*.$Type" | Select-Object -First 1
if ($parts) {
  $file = Join-Path $Dest ($parts[0].Name -replace '\.part\d+$','')
  Write-Host "Joining parts into $(Split-Path $file -Leaf)"
  $o = [IO.File]::Create($file)
  foreach ($p in $parts) { $i = [IO.File]::OpenRead($p.FullName); $i.CopyTo($o); $i.Close() }
  $o.Close(); $parts | Remove-Item
  $file = Get-Item $file
}
Write-Host 'Verifying checksum...'
$expected = (Get-Content (Join-Path $Dest 'SHA256SUMS') | Where-Object { $_ -match [regex]::Escape($file.Name) }) -split '\s+' | Select-Object -First 1
if ((Get-FileHash $file.FullName -Algorithm SHA256).Hash -ne $expected.ToUpper()) { throw 'Checksum mismatch - download again.' }
Write-Host "Verified: $($file.FullName)" -ForegroundColor Green
if ($Type -eq 'wsl') {
  wsl --update
  wsl --install --from-file $file.FullName --name YOBIS --location (Join-Path $Dest 'wsl')
} else {
  Write-Host 'Write the ISO to a USB stick with Rufus (rufus.ie). Pick the USB stick carefully - it is erased.'
}
