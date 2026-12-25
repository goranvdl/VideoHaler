#requires -Version 7.4
# Deze proef gebruikt de echte setup met aparte Start-, profiel- en registerlocaties.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Setup,
    [string]$Application,
    [switch]$Public
)
. "$PSScriptRoot\release-common.ps1"
$Setup = (Resolve-Path -LiteralPath $Setup).Path
$pkg = Get-Project
$product = $pkg.metadata.product
$version = $pkg.version
$testKey = "HKCU:\Software\${product}InstallerTest"
if (Test-Path -LiteralPath $testKey) { throw 'De geïsoleerde testsleutel bestaat al. Rond de andere installatieproef eerst af.' }
if (!$Application) {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Geen Cargo-uitvoermap beschikbaar.' }
    $Application = "$($metadata.target_directory)\$($Pinned.target)\release\$product.exe"
}
$Application = (Resolve-Path -LiteralPath $Application).Path
$work = Join-Path ([IO.Path]::GetTempPath()) ("$product proef Zoë " + [guid]::NewGuid().ToString('N'))
$program = "$work\program"
$oldSetup = Join-Path $Cache ("installerproef-" + [guid]::NewGuid().ToString('N') + '.exe')
$marker = "$work\.videohaler-installtest"
$media = "$work\media\Kleuren 🎬.mp4"
$prefs = "$work\data\settings.json"
$unknown = "$program\extra.txt"
$unknownTool = "$program\tools\onbekend.exe"
$report = [Collections.Generic.List[string]]::new()

function Test-Step([bool]$Pass,[string]$Description) {
    if (!$Pass) { throw "Installatieproef mislukt. $Description" }
    $report.Add($Description)
    Write-Host "OK  $Description"
}
function Invoke-TestSetup([string]$Exe,[int]$Expected) {
    if (!(Test-Path -LiteralPath $marker -PathType Leaf)) { throw 'Markering voor installatieproef ontbreekt.' }
    $proc = Start-Process -FilePath $Exe -WindowStyle Hidden -ArgumentList "/S /TESTDIR=""$work""" -PassThru
    if (!$proc.WaitForExit(120000)) { throw 'Installatie reageert niet meer.' }
    Test-Step ($proc.ExitCode -eq $Expected) "Stille installatie van $([IO.Path]::GetFileName($Exe)) geeft $Expected (waargenomen $($proc.ExitCode))."
}
function Test-Installed([string]$ExpectedVersion, [switch]$WithoutTools) {
    $reg = Get-ItemProperty -LiteralPath $testKey
    Test-Step ($reg.DisplayVersion -eq $ExpectedVersion -and $reg.InstallLocation -eq $program -and
        $reg.QuietUninstallString -eq """$program\Uninstall.exe"" /S" -and
        $reg.UninstallString -eq """$program\Uninstall.exe""") "Registratie van versie $ExpectedVersion en geciteerde verwijderopdrachten."
    Test-Step ((Test-Path -LiteralPath "$work\start\$product.lnk") -and
        @(Get-ChildItem -LiteralPath "$work\start" -Filter '*.lnk').Count -eq 1 -and
        !(Test-Path -LiteralPath "$work\desktop\$product.lnk")) 'Eén snelkoppeling in Start en geen ongevraagde bureaubladsnelkoppeling.'
    $app = Read-Binary "$program\$product.exe"
    Test-Step ($app.architecture -eq 'Amd64') 'De geïnstalleerde app is een x64-programma.'
    if ($WithoutTools) {
        Test-Step (@(Get-ChildItem -LiteralPath "$program\tools" -Force).Count -eq 0) 'Publieke installatie bevat geen hulpmiddelen.'
    } else {
        foreach ($name in $Hashes.Keys) { Assert-Digest "$program\tools\$name" $Hashes[$name] }
        Test-Step $true 'De vier hulpmiddelen hebben de verwachte SHA-256.'
    }
    Assert-Digest "$program\licenses\$product-GPL-3.0.txt" (Get-FileHash -LiteralPath "$Root\LICENSE").Hash
    foreach ($doc in 'THIRD_PARTY_NOTICES.md','licenses\rust.txt','licenses\rust-std.html','licenses\ffmpeg-gpl3.txt') {
        if (!(Test-Path -LiteralPath "$program\$doc")) { throw "Ontbrekend bestand $doc." }
    }
}

# Het nummer van het proefpakket wijkt af, de app is bewust dezelfde build.
$previous = '0.9.9'
$null = & "$PSScriptRoot\package.ps1" -Application $Application -Output $oldSetup -TestVersion $previous -Public:$Public
New-Item -ItemType Directory -Path "$work\data","$work\media" | Out-Null
New-Item -ItemType File -Path $marker | Out-Null
Write-Host "Geïsoleerde testmap $work"
try {
    Invoke-TestSetup $oldSetup 0
    Test-Installed $previous -WithoutTools:$Public
    $appHash = (Get-FileHash -LiteralPath "$program\$product.exe").Hash
    Set-Content -LiteralPath $unknown -Value 'onbekend, moet blijven'
    @{ schema = 1; folder = "$work\media" } | ConvertTo-Json | Set-Content -LiteralPath $prefs
    $encoder = if ($Public) { "$ToolDir\ffmpeg.exe" } else { "$program\tools\ffmpeg.exe" }
    Assert-Digest $encoder $Hashes['ffmpeg.exe']
    & $encoder -hide_banner -nostdin -loglevel error -n -f lavfi -i 'testsrc2=size=128x72:duration=1' -c:v libx264 $media
    if ($LASTEXITCODE) { throw 'Testvideo kon niet worden gemaakt.' }
    $saved = [ordered]@{}
    foreach ($path in $unknown,$prefs,$media) {
        $saved[$path] = (Get-FileHash -LiteralPath $path).Hash
    }
    $mutex = [Threading.Mutex]::new($false,"Local\$product")
    try { Invoke-TestSetup $Setup 32 } finally { $mutex.Dispose() }
    $locked = if ($Public) { "$program\$product.exe" } else { "$program\tools\ffprobe.exe" }
    $held = [IO.File]::OpenRead($locked)
    try { Invoke-TestSetup $Setup 5 } finally { $held.Dispose() }
    Assert-Digest "$program\$product.exe" $appHash
    Test-Installed $previous -WithoutTools:$Public
    Test-Step $true 'Na een geblokkeerde bestandswissel zijn de vorige app en pakketversie intact.'
    if (!$Public) { Remove-Item -LiteralPath "$program\tools\ffprobe.exe" }
    Invoke-TestSetup $Setup 0
    Test-Installed $version -WithoutTools:$Public
    if ($Public) {
        # Laat de productiecode met de originele downloads de lege installatie vullen.
        $previousTest = $env:VIDEOHALER_INSTALL_TEST
        try {
            $env:VIDEOHALER_INSTALL_TEST = $work
            & cargo test --manifest-path "$Root\Cargo.toml" --locked --test engine -- installed_public_setup --ignored --exact --nocapture
            Test-Step ($LASTEXITCODE -eq 0) 'Lokale eerste start via de productiecode, 4K met AAC en M4A volledig gedecodeerd in de proefinstallatie.'
        } finally { $env:VIDEOHALER_INSTALL_TEST = $previousTest }
    }
    Set-Content -LiteralPath $unknownTool -Value 'Onbekend testbestand, nooit uitvoeren.'
    $saved[$unknownTool] = (Get-FileHash -LiteralPath $unknownTool).Hash
    Invoke-TestSetup $Setup 0
    Test-Installed $version
    foreach ($entry in $saved.GetEnumerator()) { Assert-Digest $entry.Key $entry.Value }
    Read-Binary "$program\$product.exe" | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath "$Cache\installed-app.json"
    $sign = Get-AuthenticodeSignature -LiteralPath $Setup
    if ($sign.Status -eq 'Valid') {
        foreach ($file in "$program\$product.exe","$program\Uninstall.exe") {
            $signature = Get-AuthenticodeSignature -LiteralPath $file
            Test-Step ($signature.Status -eq 'Valid' -and $signature.SignerCertificate.Thumbprint -eq $sign.SignerCertificate.Thumbprint) "Dezelfde ondertekenaar voor $([IO.Path]::GetFileName($file)) en setup."
        }
    } elseif ($sign.Status -ne 'NotSigned') { throw 'Ongeldige Authenticode-handtekening op de setup.' }

    $process = Start-Process -FilePath "$program\Uninstall.exe" -WindowStyle Hidden -ArgumentList '/S' -Wait -PassThru
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    while (((Test-Path -LiteralPath $testKey) -or (Test-Path -LiteralPath "$program\Uninstall.exe")) -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 100
    }
    Test-Step ($process.ExitCode -eq 0 -and !(Test-Path -LiteralPath $testKey) -and
        !(Test-Path -LiteralPath "$work\start\$product.lnk") -and
        @(Get-ChildItem -LiteralPath $program -Force).Count -eq 2 -and
        @(Get-ChildItem -LiteralPath "$program\tools" -Force).Count -eq 1) 'Stil verwijderen is voltooid. App, vier hulpmiddelen, testsleutel en snelkoppeling zijn weg.'
    foreach ($entry in $saved.GetEnumerator()) {
        Assert-Digest $entry.Key $entry.Value
        Test-Step $true "Ongewijzigd na upgrade, reparatie, herinstallatie en verwijderen, $([IO.Path]::GetFileName($entry.Key)) SHA-256 $($entry.Value)."
    }
    $report | Set-Content -LiteralPath "$Cache\install-test.txt"
    # Alleen de in deze proef aangemaakte bestanden opruimen.
    foreach ($path in $unknownTool,$unknown,$prefs,$media,$marker) { Remove-Item -LiteralPath $path }
    foreach ($path in "$program\tools",$program,"$work\data","$work\media","$work\start",$work) { [IO.Directory]::Delete($path,$false) }
} finally {
    if (Test-Path -LiteralPath $oldSetup) { Remove-Item -LiteralPath $oldSetup }
}
