# Build and test both launchers on native Windows x64.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
$rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1
if (!$rc) { throw 'Windows SDK resource compiler missing' }
New-Item -ItemType Directory -Force ../../release | Out-Null
foreach ($cpu in 'AVX2','AVX512') {
    $flags = @('--edition','2021','-Dwarnings')
    $defines = @()
    if ($cpu -eq 'AVX512') {
        $flags += @('--cfg','avx512')
        $defines += '/dAVX512'
    }
    & $rc.FullName /nologo @defines /fo rustion.res rustion.rc
    rustc @flags --test main.rs -o unit.exe
    ./unit.exe
    rustc @flags -C opt-level=s -C lto -C panic=abort -C link-arg=rustion.res main.rs -o "../../release/Rustion-Preview-0.1.1-$cpu.exe"
}
