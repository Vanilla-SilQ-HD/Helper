# Optional machine-wide installation. Portable use only requires Helper.exe.
[CmdletBinding(SupportsShouldProcess)]
param([Parameter(Mandatory)][string]$Source)
$ErrorActionPreference = 'Stop'
$sourceFile = Get-Item -LiteralPath $Source
if ($sourceFile.VersionInfo.ProductName -cne 'Helper' -or
    $sourceFile.VersionInfo.OriginalFilename -cne 'Helper.exe') {
    throw 'Select the Windows build of Helper.exe.'
}
$folder = Join-Path $env:ProgramFiles 'Helper'
$target = Join-Path $folder 'Helper.exe'
if (!$PSCmdlet.ShouldProcess($target, 'Install Helper and update existing startup tasks')) { return }
if (!([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this optional installer as administrator, or start Helper.exe directly.'
}
if ((Test-Path -LiteralPath $target) -and (Get-Item -LiteralPath $target).VersionInfo.ProductName -cne 'Helper') {
    throw "Another program is already installed at $target."
}
# Helper is a common executable name. Never stop unrelated applications by name.
$oldTarget = Join-Path $env:ProgramFiles 'ASUS Laptop Control\asus-laptop-control.exe'
$running = Get-Process -Name Helper,asus-laptop-control,GHelper_Rust -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -in @($target, $oldTarget, $sourceFile.FullName) }
if ($running) { throw 'Quit Helper and the previous Rust port from the tray, then retry.' }

New-Item -ItemType Directory -Force -Path $folder | Out-Null
if ($sourceFile.FullName -ne $target) {
    $new = Join-Path $folder 'Helper.install'
    Copy-Item -LiteralPath $sourceFile.FullName -Destination $new -Force
    if ((Get-FileHash -LiteralPath $new).Hash -ne (Get-FileHash -LiteralPath $sourceFile.FullName).Hash) {
        throw 'The copied file differs from the source.'
    }
    if (Test-Path -LiteralPath $target) {
        [IO.File]::Replace($new, $target, (Join-Path $folder 'Helper.previous'))
    } else {
        Move-Item -LiteralPath $new -Destination $target
    }
}
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Helper.lnk'))
$link.TargetPath = $target
$link.WorkingDirectory = $folder
$link.Save()

# Preserve the task identities and arguments used by existing Rust installations.
foreach ($name in 'ASUS Laptop Control', 'ASUS Laptop Control Boot') {
    $task = Get-ScheduledTask -TaskPath '\' -TaskName $name -ErrorAction SilentlyContinue
    if ($task -and $task.Actions.Count -eq 1) {
        $task.Actions[0].Execute = $target
        $task | Set-ScheduledTask | Out-Null
    }
}
"Installed Helper $((Get-Item -LiteralPath $target).VersionInfo.ProductVersion) at $target"
