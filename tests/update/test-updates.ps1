[CmdletBinding()]
param([switch]$Online)
$ErrorActionPreference = 'Stop'
Push-Location (Resolve-Path "$PSScriptRoot/../..")
try {
    $dir = '.cache/updater/2026.12.06'
    New-Item -ItemType Directory -Force $dir | Out-Null
    $exe = "$dir/yt-dlp.exe"
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
        Invoke-WebRequest 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.06/yt-dlp.exe' -OutFile $exe
    }
    if ((Get-FileHash $exe -Algorithm SHA256).Hash -ne 'ac8abef21e2c2a6a341cff7969b05497aad40390b22beb5ab1bd1cdcf8792df5') {
        throw 'Afwijkende controlesom van de vorige yt-dlp-testversie.'
    }
    # De productie-updater controleert beide OpenPGP-handtekeningen vóór uitvoering.
    cargo test --locked --lib update::tests::two_releases -- --ignored --exact
    if ($LASTEXITCODE) {throw 'Herstelproef mislukt.'}
    if ($Online) {
        cargo test --locked --lib update::tests::github_round_trip -- --ignored --exact --nocapture
        if ($LASTEXITCODE) {throw 'Online-updateproef mislukt.'}
    }
} finally {
    Pop-Location
}
