$root = Split-Path -Parent $MyInvocation.MyCommand.Path

Push-Location $root
try {
  & npm run build
  if ($LASTEXITCODE -ne 0) { throw "tauri build failed: $LASTEXITCODE" }

  $msi = Get-ChildItem (Join-Path $root 'src-tauri\target\release\bundle\msi\*.msi') |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
  if (-not $msi) { throw 'MSI was not produced' }

  Copy-Item $msi.FullName (Join-Path $root 'Spotify-AdBlock.msi') -Force
  Write-Host "MSI: $(Join-Path $root 'Spotify-AdBlock.msi')"
}
finally {
  Pop-Location
}
