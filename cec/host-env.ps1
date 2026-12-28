# Dot-source in PowerShell to activate the portable, pinned CEC development environment.
# Process-local variables only: no registry, system PATH, serial, or device modification.
param([string]$ToolsRoot='C:\workspace\cec-tools', [string]$SdkRoot='C:\workspace\CECDockSDK')
$ErrorActionPreference = 'Stop'
$pythonBin = Join-Path $ToolsRoot 'venv\Scripts'
$makeBin = Join-Path $ToolsRoot 'make-4.4.1\bin'
$armBin = Join-Path $ToolsRoot 'arm-gnu-14.2-x64\bin'
foreach ($file in @((Join-Path $pythonBin 'python.exe'),(Join-Path $makeBin 'make.exe'),(Join-Path $armBin 'arm-none-eabi-gcc.exe'),(Join-Path $SdkRoot 'sdk\tools\checkenv.py'))) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing CEC development prerequisite: $file" }
}
$pin = '47115b38ff8354b0116bc1a3c13e701db01a58fe'
$head = git -C $SdkRoot rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $head.Trim() -ne $pin) { throw 'Unexpected CEC SDK commit' }
$env:PATH = "$pythonBin;$makeBin;$armBin;$env:PATH"
$env:TOOLCHAIN = $armBin.Replace('\','/')
$env:CEC_SDK_ROOT = $SdkRoot
& (Join-Path $pythonBin 'python.exe') -I (Join-Path $SdkRoot 'sdk\tools\checkenv.py')
if ($LASTEXITCODE -ne 0) { throw 'Vendor checkenv failed; do not build' }
