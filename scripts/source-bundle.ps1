#requires -Version 7.4
# Afzonderlijke voorbereiding voor licentiecontrole. Deze bestanden worden
# nooit door het programma uitgevoerd of in de installatie opgenomen.
[CmdletBinding()]
param([switch]$Offline)
. "$PSScriptRoot\release-common.ps1"
$pkg = Get-Project
$sources = Get-Content -LiteralPath "$Root\installer\sources.json" -Raw | ConvertFrom-Json
$dir = "$Cache\sources"
New-Item -ItemType Directory -Force $dir,"$Root\dist" | Out-Null
$collection = [ordered]@{}
foreach ($part in $sources) {
    if ($part.file -notmatch '^[a-z0-9][a-z0-9._-]+$' -or $part.url -notmatch '^https://') { throw 'Onverwachte bronverwijzing.' }
    $path = Join-Path $dir $part.file
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) {
        if ($Offline) { throw "Bron ontbreekt in cache ($path)." }
        $temp = "$path.$([Guid]::NewGuid().ToString('N')).part"
        try {
            if ($part.PSObject.Properties['revision']) {
                $repo = "$Cache\vo-amr.git"
                if (!(Test-Path -LiteralPath $repo)) {
                    git clone --bare --quiet $part.url $repo
                    if ($LASTEXITCODE) { throw 'Bronopslag van vo-amrwbenc ontbreekt.' }
                }
                git "--git-dir=$repo" archive --format=tar "--output=$temp" $part.revision
            } else {
                & "$env:SystemRoot\System32\curl.exe" --proto '=https' --proto-redir '=https' --fail --show-error --silent --location --max-redirs 5 --connect-timeout 20 --max-time 300 --retry 2 -o $temp -- $part.url
            }
            if ($LASTEXITCODE) { throw "Ophalen van $($part.file) mislukt." }
            Assert-Digest $temp $part.sha256
            [IO.File]::Move($temp,$path)
        } finally {
            if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
        }
    }
    Assert-Digest $path $part.sha256
    $collection["archives/$($part.file)"] = $path
}
foreach ($file in 'THIRD_PARTY_NOTICES.md','docs/RELEASE.md','installer/sources.json','installer/toolchain.json',
    'installer/hashes.json','licenses/ffmpeg-build.txt','licenses/ffmpeg-libraries.txt','licenses/ffmpeg-gpl3.txt',
    'licenses/yt-dlp-components.txt','licenses/yt-dlp.txt','licenses/deno.md','licenses/v8.txt','licenses/typescript.txt',
    'tests/update/SHA2-256SUMS','tests/update/SHA2-256SUMS.sig','assets/keys/yt-dlp.asc') {
    $collection[$file] = Join-Path $Root $file
}
$filename = "$($pkg.metadata.product)-Bronnen-derden-$($pkg.version).zip"
$output = "$Root\dist\$filename"
$staged = "$Cache\bronnen-$([guid]::NewGuid().ToString('N')).zip"
$archive = [IO.Compression.ZipFile]::Open($staged,'Create')
try {
    foreach ($item in $collection.GetEnumerator()) {
        $mode = if ($item.Key.StartsWith('archives/')) { 'NoCompression' } else { 'Optimal' }
        $entry = $archive.CreateEntry($item.Key,$mode)
        $entry.LastWriteTime = [DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
        $inputStream = [IO.File]::OpenRead($item.Value)
        $outputStream = $entry.Open()
        try { $inputStream.CopyTo($outputStream) } finally { $inputStream.Dispose(); $outputStream.Dispose() }
    }
} finally { $archive.Dispose() }
$archive = [IO.Compression.ZipFile]::OpenRead($staged)
try {
    foreach ($part in $sources) {
        $stream = $archive.GetEntry("archives/$($part.file)").Open()
        try {
            $actual = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream))
            if ($actual -ne $part.sha256) { throw "Afwijkend bronbestand na samenstellen ($($part.file))." }
        } finally { $stream.Dispose() }
    }
} finally { $archive.Dispose() }
[IO.File]::Move($staged,$output,$true)
Get-FileHash -LiteralPath $output
