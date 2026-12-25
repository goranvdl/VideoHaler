#requires -Version 7.4
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$Root = Split-Path $PSScriptRoot
$Cache = Join-Path $Root '.cache'
$ToolDir = Join-Path $Root 'tools'
$Pinned = Get-Content -LiteralPath "$Root\installer\toolchain.json" -Raw | ConvertFrom-Json
$Hashes = Get-Content -LiteralPath "$Root\installer\hashes.json" -Raw | ConvertFrom-Json -AsHashtable
$Nsis = Join-Path $Cache "nsis-$($Pinned.nsis)"

function Get-Project {
    $meta = & cargo metadata --format-version 1 --no-deps --locked --manifest-path "$Root\Cargo.toml"
    if ($LASTEXITCODE) { throw 'Cargo-metadata ontbreekt.' }
    $package = ($meta | ConvertFrom-Json).packages[0]
    if ($package.version -notmatch '^\d+\.\d+\.\d+$' -or $package.metadata.product -notmatch '^[A-Za-z0-9]+$') {
        throw 'Controleer productnaam en numeriek versienummer in Cargo.toml.'
    }
    return $package
}

function Assert-Digest([string]$Path, [string]$Sha256) {
    if ($Sha256 -notmatch '^[a-f0-9]{64}$' -or (Get-FileHash -LiteralPath $Path).Hash -ne $Sha256) {
        throw "SHA-256 komt niet overeen met de vastgelegde waarde voor $Path."
    }
}

function Read-Binary([string]$Path, [string]$Machine='Amd64') {
    # Controleer zowel de normale imports als de vertraagde DLL-imports.
    $stream = [IO.File]::OpenRead($Path)
    try {
        $pe = [System.Reflection.PortableExecutable.PEReader]::new($stream)
        if ($pe.PEHeaders.CoffHeader.Machine.ToString() -ne $Machine) { throw "Verkeerde architectuur voor $Path." }
        $header = $pe.PEHeaders.PEHeader
        $imports = foreach ($delayed in @($false, $true)) {
            if ($delayed) {
                $table = $header.DelayImportTableDirectory
                $size = 32
                $offset = 4
            } else {
                $table = $header.ImportTableDirectory
                $size = 20
                $offset = 12
            }
            if (!$table.Size) { continue }
            $data = $pe.GetSectionData($table.RelativeVirtualAddress).GetReader()
            for ($n=0; $n+$size -le $table.Size; $n += $size) {
                $data.Offset = $n+$offset
                $address = $data.ReadInt32()
                if (!$address) { break }
                $name = $pe.GetSectionData($address).GetReader()
                $dll = $name.ReadUTF8([Math]::Min(256,$name.Length)).Split([char]0)[0].ToLowerInvariant()
                if ($Machine -eq 'Amd64' -and ($dll -match '^(msvcp1|vcruntime|msvcr1|concrt1|python\d|libgcc|libstdc\+\+|libwinpthread)' -or
                    ($dll -notmatch '^(api|ext)-ms-' -and !(Test-Path -LiteralPath "$env:SystemRoot\System32\$dll" -PathType Leaf)))) {
                    throw "Niet-gebundelde DLL in $Path ($dll)."
                }
                $dll
            }
        }
        $pe.Dispose()
        [ordered]@{
            architecture = $Machine
            sha256 = (Get-FileHash -LiteralPath $Path).Hash.ToLowerInvariant()
            imports = @($imports | Sort-Object -Unique)
        }
    } finally { $stream.Dispose() }
}

function Test-Bundle {
    foreach ($name in 'deno.exe','ffmpeg.exe','ffprobe.exe','yt-dlp.exe') {
        Assert-Digest "$ToolDir\$name" $Hashes[$name]
        $null = Read-Binary "$ToolDir\$name"
    }
    $sig = Get-AuthenticodeSignature -LiteralPath "$ToolDir\deno.exe"
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch '^CN=Deno Land Inc\.,') {
        throw 'Ongeldige Authenticode-handtekening van Deno.'
    }
    $entry = $Pinned.downloads | Where-Object file -EQ "nsis-$($Pinned.nsis).zip"
    Assert-Digest "$Nsis\Bin\makensis.exe" $entry.compiler
    Assert-Digest "$Nsis\Bin\zlib1.dll" $entry.zlib
    $null = Read-Binary "$Nsis\Bin\makensis.exe" I386
}
