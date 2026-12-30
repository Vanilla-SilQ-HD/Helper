# Run with PowerShell 7 on Windows after cargo build --release --locked.
[CmdletBinding()]
param(
    [string]$Binary = (Join-Path $PSScriptRoot '..\target\release\Helper.exe'),
    [string]$Destination = (Join-Path $PSScriptRoot '..\target\dist'),
    [string]$Tag
)
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName
$meta = cargo metadata --format-version 1 --no-deps --locked --manifest-path (Join-Path $root 'Cargo.toml') |
    ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo package metadata.' }
$version = ($meta.packages | Where-Object name -eq 'asus-laptop-control').version
if ($version -notmatch '^\d+\.\d+\.\d+$' -or ($Tag -and $Tag -cne "v$version")) {
    throw "Expected tag v$version, got $Tag."
}
$source = Get-Item -LiteralPath $Binary
# The in-app WinHTTP client caps each download at 64 MiB.
if ($source.Length -gt 64MB) { throw 'Helper.exe exceeds the update download limit of 64 MiB.' }
$info = $source.VersionInfo
if ($info.ProductName -cne 'Helper' -or $info.OriginalFilename -cne 'Helper.exe' -or
    $info.ProductVersion -cne $version -or $info.FileVersion -cne $version) {
    throw "Expected Helper.exe version $version."
}
# Confirm an x64 Windows GUI program without launching hardware controls.
$stream = [IO.BinaryReader]::new($source.OpenRead())
try {
    $stream.BaseStream.Position = 0x3c
    $pe = $stream.ReadUInt32()
    $stream.BaseStream.Position = $pe
    if ($stream.ReadUInt32() -ne 0x4550 -or $stream.ReadUInt16() -ne 0x8664) {
        throw 'Expected an x64 Portable Executable.'
    }
    $stream.BaseStream.Position = $pe + 24 + 68
    if ($stream.ReadUInt16() -ne 2) { throw 'Expected the Windows GUI subsystem.' }
} finally {
    $stream.Dispose()
}

$dest = (New-Item -ItemType Directory -Force -Path $Destination).FullName
$exe = Join-Path $dest 'Helper.exe'
$zip = Join-Path $dest 'Helper-Windows-x64.zip'
Copy-Item -LiteralPath $source.FullName -Destination $exe -Force
$files = @($exe)
foreach ($name in 'LICENSE', 'NOTICE', 'THIRD-PARTY-LICENSES.txt', 'docs/README.txt') {
    $files += (Join-Path $root $name)
}
Compress-Archive -LiteralPath $files -DestinationPath $zip -Force
$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try {
    if ($archive.Entries.Count -ne $files.Count) { throw 'Unexpected ZIP contents.' }
    foreach ($path in $files) {
        $entry = $archive.GetEntry([IO.Path]::GetFileName($path))
        $inputStream = $entry.Open()
        try {
            if ((Get-FileHash -InputStream $inputStream).Hash -cne (Get-FileHash -LiteralPath $path).Hash) {
                throw "Corrupt ZIP entry $(Split-Path -Leaf $path)"
            }
        } finally {
            $inputStream.Dispose()
        }
    }
} finally {
    $archive.Dispose()
}
$checksums = foreach ($path in $exe, $zip) {
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant()
    "$hash  $(Split-Path -Leaf $path)"
}
$checksums | Set-Content -LiteralPath (Join-Path $dest 'SHA256SUMS.txt') -Encoding ascii
Write-Output "Helper $version for Windows x64"
Write-Output $checksums
