& {
    $ErrorActionPreference = 'Stop'
    if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64') {
        throw 'No Zidren binary for this platform. See https://github.com/zidren-lab/zidren/releases'
    }
    $release = 'latest/download'
    if ($env:ZIDREN_VERSION) {
        if ($env:ZIDREN_VERSION -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Invalid ZIDREN_VERSION' }
        $release = "download/v$env:ZIDREN_VERSION"
    }
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $bin = Join-Path $cargoHome 'bin'
    $asset = 'zidren-x86_64-pc-windows-msvc.exe'
    $url = "https://github.com/zidren-lab/zidren/releases/$release/$asset"
    $null = New-Item -ItemType Directory -Force -Path $bin
    $temp = Join-Path $bin ([IO.Path]::GetRandomFileName())
    try {
        Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile $temp
        $expected = (Get-Content -LiteralPath $temp -Raw).Trim()
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $temp
        $hash = (Get-FileHash -LiteralPath $temp -Algorithm SHA256).Hash
        if ($expected -ne "$hash  $asset") { throw 'Zidren checksum mismatch' }
        $dest = Join-Path $bin 'zidren.exe'
        Move-Item -LiteralPath $temp -Destination $dest -Force
        Write-Output "Installed $dest"
        if ($env:Path.Split(';') -notcontains $bin) { Write-Output "Add $bin to PATH to use zidren." }
    } finally {
        if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force }
    }
}
