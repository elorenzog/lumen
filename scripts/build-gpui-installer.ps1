param([string]$Wix="$HOME\AppData\Local\tauri\WixTools314")
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
New-Item -ItemType Directory -Force release | Out-Null
cargo build --release --locked
if($LASTEXITCODE -ne 0){throw 'No se pudo compilar LUMEN'}
$version=(Select-String -Path crates/app/Cargo.toml -Pattern '^version = "([0-9.]+)"$').Matches[0].Groups[1].Value
node scripts/gpui-manifest.mjs
if($LASTEXITCODE -ne 0){throw 'Error al preparar el manifiesto'}
function Invoke-LumenWix([string]$Tool,[string]$Options){
 $proc=Start-Process -FilePath "$Wix\$Tool.exe" -ArgumentList $Options -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$pwd\target\$Tool.log" -RedirectStandardError "$pwd\target\$Tool-err.log"
 Get-Content "target\$Tool.log" -Tail 8
 Get-Content "target\$Tool-err.log" -Tail 8
 if($proc.ExitCode -ne 0){throw "Error de WiX en $Tool"}
}
Invoke-LumenWix candle '-nologo -arch x64 -out target\lumen.wixobj target\lumen.wxs'
Invoke-LumenWix light "-nologo -sval -spdb -ext WixUIExtension -cultures:es-es -out release\LUMEN-$version-x64.msi target\lumen.wixobj"
$exe=Get-Item release\LUMEN-$version-x64.msi
if ($env:TAURI_SIGNING_PRIVATE_KEY -or $env:TAURI_SIGNING_PRIVATE_KEY_PATH) {
    & node_modules\.bin\tauri.cmd signer sign --app-version $version $exe.FullName
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo firmar el MSI de Lumen' }
} else {
    Write-Warning 'MSI para instalación manual. Para publicar una actualización automática, firma el MSI y adjunta también su .sig.'
}
(Get-FileHash $exe.FullName).Hash+'  '+$exe.Name | Set-Content release\LUMEN-SHA256.txt -Encoding ascii
$exe|Select-Object FullName,Length
