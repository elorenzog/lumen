# Windows PowerShell runs this after Lumen has verified the signed package.
$ErrorActionPreference = 'Stop'
$log = Join-Path (Split-Path -Parent (Split-Path -Parent $env:LUMEN_MSI)) 'Lumen.log'
$installed = Join-Path $env:LOCALAPPDATA 'Programs\Lumen\Lumen.exe'
try {
    $parent = Get-Process -Id ([int]$env:LUMEN_PARENT) -ErrorAction SilentlyContinue
    if ($parent -and !$parent.WaitForExit(60000)) { throw 'Lumen sigue abierto' }
    # Deny writes or replacement between checking the digest and running MSI.
    $stream = [IO.File]::OpenRead($env:LUMEN_MSI)
    try {
        $sha = [Security.Cryptography.SHA256]::Create()
        try {
            $digest = [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '')
        } finally {
            $sha.Dispose()
        }
        if ($digest -ne $env:LUMEN_HASH) {
            throw 'El instalador ha cambiado'
        }
        $arguments = '/i "' + $env:LUMEN_MSI + '" /passive /norestart'
        $process = Start-Process -FilePath "$env:SystemRoot\System32\msiexec.exe" -ArgumentList $arguments -PassThru -Wait
        if ($process.ExitCode -notin 0,3010) { throw "MSI $($process.ExitCode)" }
    } finally {
        $stream.Dispose()
    }
    Start-Process -FilePath $installed -WorkingDirectory (Split-Path -Parent $installed)
    Add-Content -LiteralPath $log -Encoding UTF8 -Value 'MSI OK' -ErrorAction SilentlyContinue
} catch {
    Add-Content -LiteralPath $log -Encoding UTF8 -Value "MSI Error $($_.Exception.Message)" -ErrorAction SilentlyContinue
    Start-Process -FilePath $env:LUMEN_PREVIOUS -ArgumentList '--update-failed' -WorkingDirectory (Split-Path -Parent $env:LUMEN_PREVIOUS)
}
