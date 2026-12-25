#requires -Version 7.4
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Application,
    [Parameter(Mandatory)][string]$Output,
    [switch]$Public,
    [ValidatePattern('^[0-9a-fA-F]{40}$')][string]$SigningThumbprint,
    [ValidatePattern('^https://[a-zA-Z0-9./_-]+$')][string]$TimestampServer='https://timestamp.digicert.com',
    [ValidatePattern('^\d+\.\d+\.\d+$')][string]$TestVersion
)
. "$PSScriptRoot\release-common.ps1"
$project = Get-Project
$product = $project.metadata.product
$version = $project.version
$Output = [IO.Path]::GetFullPath($Output, $PWD.Path)
if ($TestVersion) {
    if (!$Output.StartsWith("$Cache\",[StringComparison]::OrdinalIgnoreCase)) { throw 'Een proefversie hoort in de bouwcache.' }
    $version = $TestVersion
}
$payload = Join-Path $Cache ('payload-' + [guid]::NewGuid().ToString('N'))
$paths = [Collections.Generic.List[string]]::new()
function Add-Payload([string]$Source,[string]$Relative) {
    if ($Relative -notmatch '^(tools\\|licenses\\)?[a-z0-9][a-z0-9_.-]*$') { throw "Ongeldige pakketnaam $Relative" }
    Copy-Item -LiteralPath $Source -Destination "$payload\$Relative"
    $paths.Add($Relative)
}
function Set-Signature([string]$Path) {
    & $signTool sign /sha1 $SigningThumbprint /fd SHA256 /tr $TimestampServer /td SHA256 $Path
    if ($LASTEXITCODE) { throw 'Ondertekening mislukt.' }
    & $signTool verify /pa $Path
    if ($LASTEXITCODE) { throw 'Ongeldige handtekening.' }
}
Test-Bundle
New-Item -ItemType Directory -Path "$payload\tools","$payload\licenses" | Out-Null
$saveNsisDir = $env:NSISDIR
try {
    Add-Payload $Application "$product.exe"
    Add-Payload "$Root\assets\$product.ico" "$product.ico"
    Add-Payload "$Root\LICENSE" "licenses\$product-GPL-3.0.txt"
    $sysroot = rustc --print sysroot
    if ($LASTEXITCODE) { throw 'De standaardbibliotheek van Rust ontbreekt.' }
    Add-Payload "$sysroot\share\doc\rust\COPYRIGHT-library.html" 'licenses\rust-std.html'
    Add-Payload "$Root\THIRD_PARTY_NOTICES.md" 'THIRD_PARTY_NOTICES.md'
    foreach ($doc in 'deno.md','v8.txt','typescript.txt','ffmpeg-build.txt','ffmpeg-gpl3.txt','ffmpeg-libraries.txt','nsis.txt','yt-dlp.txt','yt-dlp-components.txt','rust.txt','rust-apache.txt','rust-mit.txt') {
        Add-Payload "$Root\licenses\$doc" "licenses\$doc"
    }
    $toolNames = @('deno.exe','ffmpeg.exe','ffprobe.exe','yt-dlp.exe')
    if (!$Public) {
        foreach ($name in $toolNames) {
            Add-Payload "$ToolDir\$name" "tools\$name"
            Assert-Digest "$payload\tools\$name" $Hashes[$name]
        }
    }
    $null = Read-Binary "$payload\$product.exe"
    $env:NSISDIR = $Nsis
    $argsNsis = @('/V3','/NOCD','/NOCONFIG','/INPUTCHARSET','UTF8',"/DPRODUCT=$product","/DVERSION=$version",
                  "/DOUTPUT=$Output","/DPAYLOAD=$payload")
    if ($Public) { $argsNsis += '/DPUBLIC_SETUP' }
    if ($SigningThumbprint) {
        $signTool = (Get-Command signtool.exe -CommandType Application).Source
        Set-Signature "$payload\$product.exe"
        $argsNsis += @("/DSIGNTOOL=$signTool","/DCERT=$SigningThumbprint","/DTSA=$TimestampServer")
    }
    $bytes = 0
    $lines = @('!macro ExtractPayload')
    foreach ($name in $paths) {
        $bytes += (Get-Item -LiteralPath "$payload\$name").Length
        $lines += '  File "/oname=' + $name + '" "${PAYLOAD}\' + $name + '"'
    }
    $lines += @('!macroend', '!macro ForEveryFile action')
    foreach ($name in $paths + @('Uninstall.exe')) {
        $lines += '  !insertmacro ${action} "' + $name + '"'
    }
    # Beide varianten beheren dezelfde vier vaste namen, ook na een wissel
    # tussen installatie met of zonder gebundelde hulpmiddelen.
    $lines += @('!macroend', '!macro ForRemoval action')
    foreach ($name in $paths + @('Uninstall.exe')) {
        if (!$name.StartsWith('tools\')) { $lines += '  !insertmacro ${action} "' + $name + '"' }
    }
    foreach ($name in $toolNames) {
        $lines += '  !insertmacro ${action} "tools\' + $name + '"'
    }
    $lines += '!macroend'
    $lines | Set-Content -LiteralPath "$payload\files.nsh" -Encoding utf8BOM
    $argsNsis += @("/DSIZE_KB=$([math]::Ceiling($bytes/1024))","$Root\installer\VideoHaler.nsi")
    & "$Nsis\Bin\makensis.exe" @argsNsis
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $Output)) { throw "NSIS mislukt ($LASTEXITCODE)." }
    if ($SigningThumbprint) { Set-Signature $Output }
    $null = Read-Binary $Output I386
    if ((Get-Item -LiteralPath $Output).VersionInfo.ProductVersion -ne $version) { throw 'Setupversie wijkt af.' }
    Get-FileHash -LiteralPath $Output
} finally {
    $env:NSISDIR = $saveNsisDir
    foreach ($name in $paths + @('files.nsh')) {
        $path = "$payload\$name"
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
    }
    foreach ($path in "$payload\tools","$payload\licenses",$payload) {
        if (!(Get-ChildItem -LiteralPath $path -Force)) {
            # OneDrive markeert ook lege mappen als alleen-lezen.
            Remove-Item -LiteralPath $path -Force
        }
    }
}
