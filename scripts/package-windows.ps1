<#
.SYNOPSIS
  Put the Windows build and the files it needs beside it into one archive:
    powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1   ->  houdini-bridge-mcp-windows-x86_64.zip
  Run it after `cargo build --release`. CI and the release workflow both use it.
  The Linux counterpart is package-linux.sh; keep the two file lists the same.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$name = 'houdini-bridge-mcp-windows-x86_64'
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'gateway\target' }
$temp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
$stage = Join-Path $temp $name
$zip = Join-Path $root "$name.zip"
try {
    New-Item -ItemType Directory "$stage\scripts" | Out-Null
    Copy-Item "$target\release\houdini-bridge-mcp.exe" $stage
    Copy-Item "$root\scripts\harden-firewall.ps1" "$stage\scripts"
    foreach ($item in 'docs', 'houdini_package', 'houdini_executor', 'downloader', 'reference', 'data',
                      'README.md', 'LICENSE', 'COMMERCIAL-LICENSE.md', 'THIRD-PARTY-LICENSES.md') {
        Copy-Item "$root\$item" $stage -Recurse
    }
    Get-ChildItem $stage -Recurse -Directory -Filter __pycache__ | Remove-Item -Recurse -Force
    Compress-Archive $stage $zip -Force
} finally {
    Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
}
"$name.zip: $((Get-Item $zip).Length) bytes"
