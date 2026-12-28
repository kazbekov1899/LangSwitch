# Сборка LangSwitch. Результат: dist\LangSwitch.exe
# Нужен Rust: либо MSVC-тулчейн с Visual Studio Build Tools,
# либо GNU-тулчейн (rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal).
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$gnu = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu"
if (Test-Path $gnu) {
    $env:PATH = "$gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$env:PATH"
    cargo +stable-x86_64-pc-windows-gnu build --release
} else {
    cargo build --release
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\LangSwitch.exe dist\LangSwitch.exe -Force
Get-Item dist\LangSwitch.exe | Select-Object FullName, Length
