#requires -Version 7.4
[CmdletBinding()]
param([switch]$Offline)
. "$PSScriptRoot\release-common.ps1"
New-Item -ItemType Directory -Path $Cache,$ToolDir -Force | Out-Null
if ($Offline) { $env:CARGO_NET_OFFLINE='true' }
foreach ($item in $Pinned.downloads) {
    $file = Join-Path $Cache $item.file
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) {
        if ($Offline) { throw "Ontbrekend cachebestand $file." }
        $temp = "$file.$([guid]::NewGuid().ToString('N')).part"
        try {
            & "$env:SystemRoot\System32\curl.exe" --proto '=https' --proto-redir '=https' --fail --show-error --silent --location --max-redirs 5 --connect-timeout 20 --max-time 600 --retry 2 -o $temp -- $item.url
            if ($LASTEXITCODE) { throw "Ophalen van $($item.file) mislukt." }
            Assert-Digest $temp $item.sha256
            [IO.File]::Move($temp,$file)
        } finally {
            if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
        }
    }
    Assert-Digest $file $item.sha256
}

# Ongewijzigde bytes en dezelfde gecontroleerde sleutel als de updater.
& cargo run --locked --example verify -- "$Cache\SHA2-256SUMS" "$Cache\SHA2-256SUMS.sig" "$Cache\yt-dlp.exe"
if ($LASTEXITCODE) { throw 'De ondertekende SHA-256-lijst van yt-dlp kon niet worden bevestigd.' }

function Expand-Verified([string]$Archive, [scriptblock]$Destination) {
    $zip = [IO.Compression.ZipFile]::OpenRead($Archive)
    try {
        $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
        foreach ($entry in $zip.Entries) {
            $name = $entry.FullName
            if ($name -match '[\\:\x00-\x1f]|^/|//|(^|/)\.\.?(/|$)|[. ](/|$)' -or !$seen.Add($name) -or
                (($entry.ExternalAttributes -shr 16) -band 0xf000) -eq 0xa000) {
                throw "Verdacht archiefpad in $Archive ($name)."
            }
        }
        foreach ($entry in $zip.Entries) {
            if (!$entry.Name) { continue }
            $target = & $Destination $entry.FullName
            if (!$target) { continue }
            $dir = Split-Path $target
            if (!(Test-Path -LiteralPath $dir)) { New-Item -Path $dir -ItemType Directory -Force | Out-Null }
            if ($Hashes.Contains($entry.Name) -and (Test-Path -LiteralPath $target)) {
                Assert-Digest $target $Hashes[$entry.Name]
                continue
            }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$target,$true)
        }
    } finally { $zip.Dispose() }
}

if (Test-Path -LiteralPath "$ToolDir\yt-dlp.exe") {
    Assert-Digest "$ToolDir\yt-dlp.exe" $Hashes['yt-dlp.exe']
} else { Copy-Item -LiteralPath "$Cache\yt-dlp.exe" -Destination $ToolDir }
Expand-Verified "$Cache\deno-x86_64-pc-windows-msvc.zip" { param($name)
    if ($name -ceq 'deno.exe') { "$ToolDir\deno.exe" }
}
Expand-Verified "$Cache\ffmpeg-$($Pinned.ffmpeg)-essentials_build.zip" { param($name)
    foreach ($exe in 'ffmpeg.exe','ffprobe.exe') {
        if ($name -ceq "ffmpeg-$($Pinned.ffmpeg)-essentials_build/bin/$exe") { "$ToolDir\$exe" }
    }
}
Expand-Verified "$Cache\nsis-$($Pinned.nsis).zip" { param($name)
    if ($name -cmatch '^nsis-3\.13/(Bin/(makensis\.exe|zlib1\.dll)|Contrib/.+|Include/.+|Plugins/x86-unicode/.+|Stubs/.+)$') {
        Join-Path $Cache $name
    }
}
Test-Bundle

function Confirm-Output([string]$Name,[string[]]$Arguments,[string[]]$Patterns) {
    $result = & $Name @Arguments 2>&1 | Out-String
    if ($LASTEXITCODE) { throw "$Name gaf foutcode $LASTEXITCODE." }
    foreach ($pattern in $Patterns) {
        if ($result -notmatch $pattern) { throw "Verwachte uitvoer van $Name ontbreekt ($pattern)." }
    }
}

$env:DENO_NO_UPDATE_CHECK='1'
$env:NSISDIR=$Nsis
Confirm-Output "$Nsis\Bin\makensis.exe" @('/VERSION') @("^v$([regex]::Escape($Pinned.nsis))\s*$")
Confirm-Output "$ToolDir\deno.exe" @('--version') @("^deno $([regex]::Escape($Pinned.deno)) ", 'x86_64-pc-windows-msvc')
Confirm-Output "$ToolDir\deno.exe" @('eval','console.log(21 * 2)') @('^42\s*$')
Confirm-Output "$ToolDir\yt-dlp.exe" @('--ignore-config','--no-plugin-dirs','--no-remote-components','--version') @("^$([regex]::Escape($Pinned.engine))\s*$")
Confirm-Output "$ToolDir\yt-dlp.exe" @('--ignore-config','--no-plugin-dirs','--no-remote-components','--help') @('--progress-template','--no-js-runtimes','--no-plugin-dirs','--no-remote-components','--no-exec','--no-overwrites')
foreach ($exe in 'ffmpeg','ffprobe') {
    Confirm-Output "$ToolDir\$exe.exe" @('-version') @("^$exe version $([regex]::Escape($Pinned.ffmpeg))-essentials_build-www.gyan.dev")
}
$config = & "$ToolDir\ffmpeg.exe" -hide_banner -buildconf 2>&1 | Out-String
if ($LASTEXITCODE -or $config -match 'enable-nonfree' -or $config -notmatch '--enable-static' -or $config -notmatch '--enable-version3' -or $config -notmatch '--enable-gpl') {
    throw 'FFmpeg-build of licentiekeuze wijkt af.'
}
Confirm-Output "$ToolDir\ffmpeg.exe" @('-hide_banner','-muxers') @('\bipod\b','\bmp3\b','\bmp4\b','\bmatroska\b','\bopus\b','\bogg\b','\bwebm\b')
Confirm-Output "$ToolDir\ffmpeg.exe" @('-hide_banner','-encoders') @('\baac\b','\blibmp3lame\b','\blibx264\b','\blibx265\b')
Write-Host 'Hulpmiddelen, architectuur, versies, controlesommen en handtekeningen gecontroleerd.'
