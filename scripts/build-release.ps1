#requires -Version 7.4
[CmdletBinding()]
param(
    [switch]$Offline,
    [switch]$Public,
    [ValidatePattern('^[0-9a-fA-F]{40}$')][string]$SigningThumbprint,
    [ValidatePattern('^https://[a-zA-Z0-9./_-]+$')][string]$TimestampServer='https://timestamp.digicert.com'
)
. "$PSScriptRoot\release-common.ps1"
$dist = Join-Path $Root 'dist'
$stage = Join-Path $Cache ('build-' + [guid]::NewGuid().ToString('N'))
$script:Summary = [Collections.Generic.List[string]]::new()
function Invoke-CargoStep([string[]]$Arguments) {
    Write-Host "cargo $Arguments"
    & cargo @Arguments | ForEach-Object {
        Write-Host $_
        if ($_ -match '^test result: ok\.') { $script:Summary.Add($_.Trim()) }
    }
    if ($LASTEXITCODE) { throw "cargo $Arguments gaf foutcode $LASTEXITCODE." }
}
Push-Location $Root
$start = [DateTime]::UtcNow
$previousOffline = $env:CARGO_NET_OFFLINE
$previousToolchain = $env:RUSTUP_TOOLCHAIN
try {
    if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64') {
        throw 'Een Windows x64-bouwmachine is vereist.'
    }
    if ($Offline) { $env:CARGO_NET_OFFLINE='true' }
    # De eerste bouwmachine heeft een gecontroleerde, uitsluitend lokale
    # gereedschapsomgeving. Een gewone Developer PowerShell heeft die niet nodig.
    if (!(Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath "$Cache\env.ps1")) {
        Assert-Digest "$Cache\env.ps1" 'edbae2210d8e26ab48d5fe4827335b48c2f107261422af923dbf7b0203e5f21c'
        . "$Cache\env.ps1"
    }
    foreach ($required in 'cargo','rustc','rc.exe','cl.exe','link.exe') {
        if (!(Get-Command $required -CommandType Application -ErrorAction SilentlyContinue)) {
            throw "$required ontbreekt. Gebruik een x64 Developer PowerShell met de Windows SDK. Zie docs/RELEASE.md."
        }
    }
    if ((rustc --version) -notlike "rustc $($Pinned.rust) *") {
        $env:RUSTUP_TOOLCHAIN = "$($Pinned.rust)-$($Pinned.target)"
    }
    $compiler = rustc --version --verbose
    if ($LASTEXITCODE -or $compiler -notcontains "release: $($Pinned.rust)" -or $compiler -notcontains "host: $($Pinned.target)") {
        throw "Installeer Rust $($Pinned.rust) voor $($Pinned.target), inclusief rustfmt en clippy."
    }
    $pkg = Get-Project
    $product = $pkg.metadata.product
    $version = $pkg.version
    $filename = "$product-Setup-$version-x64.exe"
    New-Item -ItemType Directory -Force $dist,$stage | Out-Null
    # Vorige uitgave bewaren onder een eigen naam, nooit verwarren met deze run.
    foreach ($old in $filename,'SHA256SUMS.txt','versions.json','BUILD.md') {
        if (Test-Path -LiteralPath "$dist\$old" -PathType Leaf) {
            [IO.File]::Move("$dist\$old","$stage\previous-$old")
        }
    }
    & "$PSScriptRoot\get-tools.ps1" -Offline:$Offline
    Invoke-CargoStep @('fmt','--all','--','--check')
    Invoke-CargoStep @('clippy','--workspace','--all-targets','--locked','--','-D','warnings')
    Invoke-CargoStep @('test','--workspace','--locked')
    if (!$script:Summary.Count) { throw 'Geen testuitvoer geregistreerd.' }
    $previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
    try {
        if ($Public) { . "$PSScriptRoot\public-flags.ps1" }
        Invoke-CargoStep @('build','--release','--locked','--target',$Pinned.target)
    } finally { $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags }
    $meta = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Cargo gaf geen uitvoermap.' }
    $app = "$($meta.target_directory)\$($Pinned.target)\release\$product.exe"
    if ($Public) {
        $bytes = [IO.File]::ReadAllBytes($app)
        foreach ($enc in [Text.Encoding]::ASCII,[Text.Encoding]::Unicode) {
            if ($enc.GetString($bytes).Replace('/','\').Contains($env:USERPROFILE,[StringComparison]::OrdinalIgnoreCase)) {
                throw 'Er staat nog een lokaal gebruikerspad in het programma.'
            }
        }
    }
    if ((Get-Item -LiteralPath $app).VersionInfo.ProductVersion -ne $version) { throw 'Verkeerde productversie in de app.' }
    & "$PSScriptRoot\notices.ps1"
    $options = @{Application=$app;Output="$stage\$filename";Public=$Public}
    if ($SigningThumbprint) { $options.SigningThumbprint=$SigningThumbprint; $options.TimestampServer=$TimestampServer }
    & "$PSScriptRoot\package.ps1" @options
    & "$PSScriptRoot\test-install.ps1" -Setup "$stage\$filename" -Application $app -Public:$Public
    $components = [ordered]@{}
    if ($Public) {
        $buildClass = 'public-preview'
        $packageNote = 'Publieke preview zonder meegeleverde hulpmiddelen. De app haalt de vier gecontroleerde hulpmiddelen bij het eerste gebruik op of gebruikt bestaande, gecontroleerde bestanden in tools.'
    } else {
        $buildClass = 'internal-test'
        $packageNote = 'Lokale offlineversie met de vier gecontroleerde hulpmiddelen in de setup.'
        foreach ($name in $Hashes.Keys) { $components[$name] = Read-Binary "$ToolDir\$name" }
    }
    $components["$product.exe"] = Get-Content -LiteralPath "$Cache\installed-app.json" -Raw | ConvertFrom-Json
    $components[$filename] = Read-Binary "$stage\$filename" I386
    $end = [DateTime]::UtcNow
    [ordered]@{
        product = $product
        version = $version
        builtUtc = $end.ToString('o')
        buildClass = $buildClass
        bundledTools = !$Public
        verifiedToolHashes = $Hashes
        signed = [bool]$SigningThumbprint
        cargoLockSha256 = (Get-FileHash -LiteralPath "$Root\Cargo.lock").Hash.ToLowerInvariant()
        rustc = $compiler
        msvc = (Get-Item (Get-Command cl.exe -CommandType Application).Source).VersionInfo.FileVersion
        sdkRc = (Get-Item (Get-Command rc.exe -CommandType Application).Source).VersionInfo.FileVersion
        toolchain = $Pinned
        executables = $components
    } | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath "$stage\versions.json"

    $lines = @("# $product $version · automatische bouwcontrole",'',
        $packageNote,'',
        "Gestart $($start.ToString('u')), afgerond $($end.ToString('u')).",
        "$([Environment]::OSVersion.VersionString), x64, PowerShell $($PSVersionTable.PSVersion), Rust $($Pinned.rust).",'',
        'Toolverificatie, rustfmt, Clippy, tests, releasebuild en NSIS zijn geslaagd.',
        'De installatieproef gebruikte een tijdelijke map en een geïsoleerde HKCU-sleutel op de bouwmachine. Voor het oude pakket is dezelfde app met een ouder installatieversienummer gebruikt.',
        'Handmatige controles en de schone VM vallen buiten deze automatische proef.','',
        '## Cargo','') + @($script:Summary | ForEach-Object { "- $_" }) + @('','## Windows-installatie','') +
        @(Get-Content -LiteralPath "$Cache\install-test.txt" | ForEach-Object { "- $_" })
    $lines | Set-Content -LiteralPath "$stage\BUILD.md"
    $records = foreach ($name in $filename,'versions.json','BUILD.md') {
        "$((Get-FileHash -LiteralPath "$stage\$name").Hash.ToLowerInvariant())  $name"
    }
    $sourceZip = "$product-Bronnen-derden-$version.zip"
    if (!$Public -and (Test-Path -LiteralPath "$dist\$sourceZip" -PathType Leaf)) {
        $records += "$((Get-FileHash -LiteralPath "$dist\$sourceZip").Hash.ToLowerInvariant())  $sourceZip"
    }
    $records | Set-Content -LiteralPath "$stage\SHA256SUMS.txt" -Encoding ascii
    foreach ($name in 'BUILD.md','versions.json','SHA256SUMS.txt',$filename) {
        [IO.File]::Move("$stage\$name","$dist\$name")
    }
    Write-Host "Opgeleverd $dist\$filename"
    Write-Host $records[0]
} catch {
    Write-Error "Bouw afgebroken. $($_.Exception.Message) Zie $stage voor bewaarde bouwresultaten." -ErrorAction Continue
    throw
} finally {
    $env:CARGO_NET_OFFLINE = $previousOffline
    $env:RUSTUP_TOOLCHAIN = $previousToolchain
    Pop-Location
}
