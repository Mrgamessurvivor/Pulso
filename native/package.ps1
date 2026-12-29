# Ejecutar con PowerShell y la cadena de Rust MSVC x64.
$ErrorActionPreference = "Stop"
# Optional Windows certificate in CurrentUser/My. No key material in the repository.
function Set-PulsoSignature {
    param([Parameter(Mandatory)][string]$Binary)
    if (!$env:PULSO_SIGN_THUMBPRINT) { Write-Host 'Sin firma digital'; return }
    if ($env:PULSO_SIGN_THUMBPRINT -notmatch '^[0-9A-Fa-f]{40}$' -or $env:PULSO_TIMESTAMP_URL -notmatch '^https?://') {
        throw 'Configura el certificado y la autoridad de sellado de tiempo.'
    }
    $cert = Get-Item -LiteralPath ("Cert:\CurrentUser\My\" + $env:PULSO_SIGN_THUMBPRINT)
    if (!$cert.HasPrivateKey -or $cert.NotAfter -lt (Get-Date)) { throw 'Certificado de firma no disponible' }
    $tool = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
        Sort-Object FullName -Descending | Select-Object -First 1
    if (!$tool) { throw 'Instala SignTool desde el SDK de Windows.' }
    & $tool.FullName sign /sha1 $cert.Thumbprint /fd SHA256 /tr $env:PULSO_TIMESTAMP_URL /td SHA256 $Binary
    if ($LASTEXITCODE -ne 0) { throw 'Error al firmar.' }
    & $tool.FullName verify /pa /tw $Binary
    if ($LASTEXITCODE -ne 0) { throw 'Firma o sello de tiempo no válidos.' }
    $sig = Get-AuthenticodeSignature -LiteralPath $Binary
    if ($sig.Status -ne 'Valid' -or !$sig.TimeStamperCertificate -or $sig.SignerCertificate.Thumbprint -ne $cert.Thumbprint) {
        throw 'No se pudo verificar el editor.'
    }
    Write-Host "Editor verificado $($sig.SignerCertificate.Subject)"
}
Push-Location $PSScriptRoot
try {
    $version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
    if ($env:PULSO_TAG -and "v$version" -ne $env:PULSO_TAG) { throw 'La etiqueta de GitHub no coincide con Cargo' }
    $web = Get-Content -LiteralPath (Join-Path $PSScriptRoot '../dist/index.html') -Encoding UTF8 -Raw
    if (!$web.Contains("Pulso " + [char]183 + " v$version</a>") -or !$web.Contains("/releases/tag/v$version`"")) { throw 'El pie de la web no coincide con Cargo' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    $release = Join-Path $target 'release'
    $output = Join-Path $target 'entrega'
    New-Item -ItemType Directory -Path $output -Force | Out-Null
    cargo test --locked --bin pulso
    if ($LASTEXITCODE -ne 0) { throw 'Pruebas fallidas' }
    cargo build --locked --release --bin pulso
    if ($LASTEXITCODE -ne 0) { throw 'Error al compilar Pulso' }
    $env:PULSO_EXE = (Resolve-Path (Join-Path $release 'pulso.exe')).Path
    Set-PulsoSignature -Binary $env:PULSO_EXE
    cargo build --locked --release --features installer --bin Pulso-Setup
    if ($LASTEXITCODE -ne 0) { throw 'Error al compilar el instalador' }
    $installer = Join-Path $release 'Pulso-Setup.exe'
    Set-PulsoSignature -Binary $installer
    $test = Start-Process -FilePath $installer -WindowStyle Hidden -ArgumentList '--check' -PassThru -Wait
    if ($test.ExitCode -ne 0) { throw 'Error al verificar el instalador y su contenido' }
    Copy-Item -LiteralPath $installer -Destination (Join-Path $output 'Pulso-Setup.exe') -Force
    Copy-Item -LiteralPath $env:PULSO_EXE -Destination (Join-Path $output 'Pulso.exe') -Force
    $checksums = foreach ($name in 'Pulso-Setup.exe','Pulso.exe') {
        $path = Join-Path $output $name
        if ((Get-Item -LiteralPath $path).VersionInfo.ProductVersion -ne $version) { throw "Version incorrecta en $name" }
        $digest = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
        "$digest  $name"
    }
    $checksums | Set-Content -LiteralPath (Join-Path $output 'SHA256SUMS.txt') -Encoding ascii
    $checksums
} finally {
    Pop-Location
}
