param([string]$Wix="$HOME\AppData\Local\tauri\WixTools314")
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
New-Item -ItemType Directory -Force release | Out-Null
node scripts/gpui-manifest.mjs
if($LASTEXITCODE -ne 0){throw 'Error al preparar el manifiesto'}
function Invoke-LumenWix([string]$Tool,[string]$Options){
 $proc=Start-Process -FilePath "$Wix\$Tool.exe" -ArgumentList $Options -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$pwd\target\$Tool.log" -RedirectStandardError "$pwd\target\$Tool-err.log"
 Get-Content "target\$Tool.log" -Tail 8
 Get-Content "target\$Tool-err.log" -Tail 8
 if($proc.ExitCode -ne 0){throw "Error de WiX en $Tool"}
}
Invoke-LumenWix candle '-nologo -arch x64 -out target\lumen.wixobj target\lumen.wxs'
Invoke-LumenWix light '-nologo -sval -spdb -ext WixUIExtension -cultures:es-es -out release\LUMEN-1.0.0-rc.1-x64.msi target\lumen.wixobj'
$exe=Get-Item release\LUMEN-1.0.0-rc.1-x64.msi
(Get-FileHash $exe.FullName).Hash+'  '+$exe.Name | Set-Content release\LUMEN-SHA256.txt -Encoding ascii
$exe|Select-Object FullName,Length
