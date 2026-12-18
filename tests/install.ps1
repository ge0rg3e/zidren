# Use a private Cargo home and fake GitHub downloads.
$ErrorActionPreference = 'Stop'
if (-not $env:Path) { $env:Path = $env:PATH }
$env:CARGO_HOME = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
$env:ZIDREN_VERSION = '0.4.6'
$asset = 'zidren-x86_64-pc-windows-msvc.exe'
$url = "https://github.com/zidren-lab/zidren/releases/download/v0.4.6/$asset"
$payload = 'binary'
function Invoke-WebRequest {
    param([switch]$UseBasicParsing, $Uri, $OutFile)
    if ($Uri -eq "$url.sha256") {
        $hash = (Get-FileHash -LiteralPath $fixture -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText($OutFile, "$hash  $asset")
    } elseif ($Uri -eq $url) {
        [IO.File]::WriteAllText($OutFile, $payload)
    } else { throw "Unexpected URL $Uri" }
}
$null = New-Item -ItemType Directory -Path $env:CARGO_HOME
try {
    $fixture = Join-Path $env:CARGO_HOME 'fixture'
    [IO.File]::WriteAllText($fixture, $payload)
    & ./scripts/install.ps1
    $payload = 'corrupt'
    try {
        & ./scripts/install.ps1
        throw 'Accepted a corrupt download'
    } catch {
        if ($_.Exception.Message -ne 'Zidren checksum mismatch') { throw }
    }
    $cli = Join-Path $env:CARGO_HOME 'bin/zidren.exe'
    if ([IO.File]::ReadAllText($cli) -ne 'binary') { throw 'Installed binary changed' }
} finally {
    Remove-Item -LiteralPath $env:CARGO_HOME -Recurse -Force
}
