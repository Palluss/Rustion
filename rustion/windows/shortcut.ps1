$ErrorActionPreference = 'Stop'
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($env:RUSTION_LINK)
$link.TargetPath = $env:RUSTION_EXE
$link.Arguments = ''
$link.WorkingDirectory = [IO.Path]::GetDirectoryName($env:RUSTION_EXE)
$link.IconLocation = $env:RUSTION_EXE + ',0'
$link.Description = 'Rustion'
$link.Save()
