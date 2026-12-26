# Run only on a fresh Windows CI machine.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Requires disposable CI runner' }
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$link = Join-Path $desktop 'Rustion AVX2.lnk'
$root = "$env:LOCALAPPDATA\Rustion\Preview-159.0.8154.74-AVX2"
$download = "$env:RUNNER_TEMP\Rustion instalação AVX2.exe"
Copy-Item ../../release/Rustion-Preview-0.1.1-AVX2.exe $download
$p = Start-Process $download -PassThru -NoNewWindow
if (!$p.WaitForExit(240000) -or $p.ExitCode -ne 0) { throw 'Launch failed' }
if (!(Test-Path $link)) { throw 'Desktop shortcut missing' }
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
if ($shortcut.TargetPath -ne "$root\Rustion.exe") { throw 'Wrong target' }
if ((Get-FileHash $download).Hash -ne (Get-FileHash $shortcut.TargetPath).Hash) { throw 'Wrong launcher' }
Remove-Item $download
$engine = Get-Item "$root\Engine\BIN\thorium.exe"
$marker = "$root\Profile\reopen-test.txt"
Set-Content $marker 'preserved'
function Get-RustionWindow {
    Get-Process thorium -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $engine.FullName -and $_.MainWindowHandle -ne 0 } | Select-Object -First 1
}
Start-Sleep -Seconds 6
$browser = Get-RustionWindow
if (!$browser) { throw 'Missing first browser window' }
Write-Output "Initial window: $($browser.MainWindowTitle)"
if (!$browser.CloseMainWindow() -or !$browser.WaitForExit(15000)) {
    Write-Warning 'Process remained after window close. Stopping only the disposable test process.'
    Stop-Process -Id $browser.Id -Force -ErrorAction Stop
    $browser.WaitForExit()
}
if (Get-RustionWindow) { throw 'First browser still open' }
Start-Process $link
Start-Sleep -Seconds 10
$second = Get-RustionWindow
if (!$second -or $second.Id -eq $browser.Id) { throw 'Could not reopen from desktop' }
Write-Output "Reopened window: $($second.MainWindowTitle)"
$null = $second.CloseMainWindow()
if ((Get-Content $marker) -ne 'preserved') { throw 'Profile lost' }
if ((Get-Item $engine.FullName).CreationTimeUtc -ne $engine.CreationTimeUtc) { throw 'Engine replaced' }
Write-Output 'Reopened from desktop after deleting the download. Profile and engine preserved.'
