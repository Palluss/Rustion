# Run only on a fresh Windows CI machine.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Requires disposable CI runner' }
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$link = Join-Path $desktop 'Rustion AVX2.lnk'
$root = "$env:LOCALAPPDATA\Rustion\Preview-159.0.8154.74-AVX2"
$download = "$PWD\Rustion-Preview-0.1.0-AVX2.exe"
Invoke-WebRequest 'https://github.com/Palluss/Rustion/releases/download/v0.1.0-preview.1/Rustion-Preview-0.1.0-AVX2.exe' -OutFile $download
if ((Get-FileHash $download).Hash -ne '5275f6e13816ec1bbf4b99ab4f8a4a195a5ff3f84ee19935185551fcbc3f9407') { throw 'Unexpected executable' }
$p = Start-Process $download -PassThru -NoNewWindow
if (!$p.WaitForExit(240000) -or $p.ExitCode -ne 0) { throw 'Launch failed' }
Write-Output "Engine installed: $(Test-Path $root\Engine\BIN\thorium.exe)"
Write-Output "Launcher installed: $(Test-Path $root\Rustion.exe)"
if (!(Test-Path $link)) { throw 'Desktop shortcut missing' }
