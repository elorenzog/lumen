param([string]$Output)
$ErrorActionPreference='Stop'
$repo=Split-Path -Parent $PSScriptRoot
if(-not $Output){$Output=Join-Path $repo 'src-tauri\tools\lumen-libvlc-helper.exe'}
$vswhere="${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if(-not (Test-Path $vswhere)){throw 'Visual Studio was not found.'}
$installation=& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if(-not $installation){throw 'The Visual C++ tools were not found.'}
$vcvars=Join-Path $installation 'VC\Auxiliary\Build\vcvars64.bat'
if(-not (Test-Path $vcvars)){throw "vcvars64.bat was not found in $installation."}
$command="call `"$vcvars`" >nul 2>&1 && cd /d `"$repo`" && cl /nologo /std:c++20 /EHsc /O2 /utf-8 `"/Fo:$Output.obj`" `"/Fe:$Output`" src-tauri/native/libvlc.cpp /link user32.lib gdi32.lib"
cmd /c $command
if($LASTEXITCODE -ne 0){throw "The LibVLC helper did not build."}
Write-Output "Built $Output"
