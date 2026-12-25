#requires -Version 7.4
# Voer na het ophalen van de crates en scripts/notices.ps1 uit in de bouwomgeving.
[CmdletBinding()]
param([switch]$Offline)
. "$PSScriptRoot\release-common.ps1"

if (!(Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath "$Cache\env.ps1")) {
    Assert-Digest "$Cache\env.ps1" 'edbae2210d8e26ab48d5fe4827335b48c2f107261422af923dbf7b0203e5f21c'
    . "$Cache\env.ps1"
}
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$target = 'x86_64-pc-windows-msvc'
$rust = '1.101.0'
$commit = '4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25'
$compiler = rustc --version --verbose
if ($LASTEXITCODE -or $compiler -notcontains "release: $rust" -or $compiler -notcontains "commit-hash: $commit" -or
    $compiler -notcontains "host: $target" -or $Pinned.rust -ne $rust -or $Pinned.target -ne $target) {
    throw "Gebruik de vastgelegde Rust $rust voor $target of controleer de bronpinnen opnieuw."
}
$sysroot = rustc --print sysroot
if ($LASTEXITCODE) { throw 'De locatie van Rust is onbekend.' }
$metadata = cargo metadata --format-version 1 --locked --filter-platform $target --offline --manifest-path "$Root\Cargo.toml"
if ($LASTEXITCODE) { throw 'Vul de Cargo-cache eerst met de vergrendelde Windows-afhankelijkheden.' }
$meta = $metadata | ConvertFrom-Json
$application = $meta.packages | Where-Object id -EQ $meta.resolve.root
$version = $application.version
$product = $application.metadata.product
$packages = @($meta.packages | Where-Object source | Sort-Object name,version)
if ($packages.Count -ne 343 -or $version -notmatch '^\d+\.\d+\.\d+$' -or $product -ne 'VideoHaler') {
    throw 'Afwijkende pakketselectie. Controleer het bronpakket en de licenties opnieuw.'
}
$store = Join-Path $Cache "rust-sources-$version"
$stage = Join-Path $store ([guid]::NewGuid().ToString('N'))
$dist = Join-Path $Root 'dist'
New-Item -ItemType Directory -Force $stage,$dist | Out-Null
$filename = "$product-Rust-bronnen-$version.zip"
$pending = Join-Path $stage $filename
$archive = Join-Path $dist $filename
$entries = [ordered]@{}
$payload = [ordered]@{}
$utf8 = [Text.UTF8Encoding]::new($false)

function Add-SourceFile([string]$Name,[string]$Path,[string]$Expected = '') {
    if ($Name -match '(^/|//|\\|:|(^|/)\.\.?(/|$))' -or $entries.Contains($Name)) {
        throw "Ongeldig of dubbel ZIP-pad $Name."
    }
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Expected -and $Expected -ne $hash) { throw "Ongeldige SHA-256 voor $Name." }
    $entries.Add($Name, $hash)
    $payload.Add($Name, $Path)
}

function Add-SourceText([string]$Name, [string]$Text) {
    if ($Text.Contains($Root,[StringComparison]::OrdinalIgnoreCase) -or
        $Text.Contains($HOME,[StringComparison]::OrdinalIgnoreCase)) {
        throw "Persoonlijk pad gevonden in $Name."
    }
    $file = Join-Path $stage $Name
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($file))
    [IO.File]::WriteAllText($file, $Text.Replace([Environment]::NewLine,[string][char]10), $utf8)
    Add-SourceFile $Name $file
}

function Add-RustSource([string]$Name,[string]$Url,[string]$Digest) {
    $file = Join-Path $store $Name
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) {
        if ($Offline) { throw "Bronbestand ontbreekt in cache: $Name." }
        $part = Join-Path $stage "$Name.part"
        & "$env:SystemRoot\System32\curl.exe" --proto '=https' --proto-redir '=https' --fail --silent --show-error --location --max-redirs 3 --connect-timeout 15 --max-time 180 --output $part -- $Url
        if ($LASTEXITCODE) { throw "Ophalen van $Name mislukt." }
        Assert-Digest $part $Digest
        [IO.File]::Move($part,$file)
    }
    Add-SourceFile "rust/$Name" $file $Digest
}

# De oorspronkelijke crates worden vergeleken met Cargo.lock, ook wanneer
# Cargo al een uitgepakte kopie in registry/src heeft.
$locked = @{}
$registry = 'registry+https://github.com/rust-lang/crates.io-index'
$lock = [IO.File]::ReadAllText("$Root\Cargo.lock")
foreach ($block in $lock -split '(?m)^\[\[package\]\]\r?$') {
    if ($block -notmatch '(?m)^source = "([^"]+)"') { continue }
    if ($Matches[1] -ne $registry) { throw 'Een externe bron valt buiten crates.io.' }
    if ($block -notmatch '(?m)^name = "([a-zA-Z0-9_-]+)"') { throw 'Ongeldige naam in Cargo.lock.' }
    $n = $Matches[1]
    if ($block -notmatch '(?m)^version = "([a-zA-Z0-9.+-]+)"') { throw 'Ongeldige versie in Cargo.lock.' }
    $v = $Matches[1]
    if ($block -notmatch '(?m)^checksum = "([0-9a-f]{64})"') { throw "SHA-256 ontbreekt voor $n $v." }
    $locked.Add("$n-$v",$Matches[1])
}
$inventory = [Collections.Generic.List[object]]::new()
$assets = [Collections.Generic.List[string]]::new()
$licences = [IO.File]::ReadAllText("$Root\licenses\rust.txt")
$special = 'x25519-dalek-3.0.0'
$skip = 'res/bubblesort-zines-secret-messages-cover.jpeg'
$omitted = 0
foreach ($p in $packages) {
    $id = "$($p.name)-$($p.version)"
    if (!$p.license -or $p.source -ne $registry -or !$locked.ContainsKey($id) -or
        !$licences.Contains("$($p.name) $($p.version) | $($p.license) | ")) {
        throw "Pakket of licentie ontbreekt voor $id. Controleer Cargo.lock en voer notices.ps1 opnieuw uit."
    }
    $index = [IO.Directory]::GetParent($p.manifest_path).Parent.Name
    if ($index -notmatch '^index\.crates\.io-[a-f0-9]{16}$') { throw 'Onbekend Cargo-register.' }
    $file = Join-Path $cargoHome "registry\cache\$index\$id.crate"
    Assert-Digest $file $locked[$id]
    $local = "crates/$id.crate"
    if ($id -ne $special) {
        Add-SourceFile $local $file $locked[$id]
    } else {
        $local = "bronmap/$id/"
        $individual = [ordered]@{}
    }
    $inventory.Add([ordered]@{
        name=$p.name; version=$p.version; license=$p.license; archiveSha256=$locked[$id]
        original="https://static.crates.io/crates/$($p.name)/$id.crate"; included=$local
    })
    $inputFile = [IO.File]::OpenRead($file)
    $gzip = [IO.Compression.GZipStream]::new($inputFile,[IO.Compression.CompressionMode]::Decompress)
    $tar = [System.Formats.Tar.TarReader]::new($gzip)
    try {
        while ($null -ne ($item = $tar.GetNextEntry())) {
            if ($item.EntryType -eq 'Directory') { continue }
            if ($item.EntryType -notin 'RegularFile','V7RegularFile' -or
                !$item.Name.StartsWith("$id/",[StringComparison]::Ordinal)) {
                throw "Onverwacht bestand in $id."
            }
            $rel = $item.Name.Substring($id.Length+1)
            if ($rel -match '(^/|//|\\|:|(^|/)\.\.?(/|$))') { throw "Ongeldig archiefpad in $id." }
            if ($id -eq $special -and $rel -ceq $skip) {
                $omitted++
                continue
            }
            if ($rel -match '\.(exe|dll|msix|msi|so|wasm|dylib|a|o|lib|obj)$' -and
                "$id/$rel" -cnotmatch '^(libloading-0\.8\.9/tests/nagisa(32|64)\.dll|ring-0\.17\.14/pregenerated/[^/]+\.o|windows_x86_64_msvc-0\.52\.6/lib/windows\.0\.52\.0\.lib)$') {
                throw "Beoordeel extra binaire inhoud voor publicatie: $id/$rel."
            }
            if ($rel -match '\.(exe|dll|lib|o|bin|dat|ttf|ttc|otf|woff2?|svg|png|jpe?g|gif|webp|ico|pdf|mp[34]|wav|ogg|flac|webm|mov|avi|mkv|zip|gz|xz)$') {
                $assets.Add("$id/$rel | $($item.Length) | $($p.license)")
            }
            if ($id -ne $special) { continue }
            $outName = "$local$rel"
            $outPath = Join-Path $stage $outName
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($outPath))
            $stream = [IO.File]::Open($outPath,[IO.FileMode]::CreateNew)
            try {
                if ($item.Length) { $item.DataStream.CopyTo($stream) }
            } finally { $stream.Dispose() }
            Add-SourceFile $outName $outPath
            $individual.Add($rel,$entries[$outName])
        }
    } finally { $tar.Dispose(); $gzip.Dispose(); $inputFile.Dispose() }
    if ($id -eq $special) {
        if (!$individual.Contains('Cargo.toml') -or !$individual.Contains('src/lib.rs') -or !$individual.Contains('LICENSE')) {
            throw 'Bronnen x25519-dalek zijn onvolledig.'
        }
        $checks = [ordered]@{files=$individual;package=$locked[$id]}
        Add-SourceText "$local.cargo-checksum.json" ($checks | ConvertTo-Json -Depth 4 -Compress)
    }
}
if ($omitted -ne 1) { throw 'Controleer de bronselectie voor x25519-dalek.' }
Add-SourceFile 'Cargo.lock' "$Root\Cargo.lock"
Add-SourceText 'licenties/rust.txt' $licences

$src = "rust-src-$rust.tar.xz"
$official = 'https://static.rust-lang.org/dist'
$checksum = '3b07a7dead424a5f21ed8a09e5b6547180db934f1236b89ad3cd72a2df677256'
$url = "$official/2026-12-24/$src"
Add-RustSource "$src.sha256" "$official/$src.sha256" '38bd40cb890dc046e74cc175baea54b9b5093f7e067efb2bd5c40b37a0348482'
if ([IO.File]::ReadAllText("$store\$src.sha256").Trim() -cne "$checksum  $src") {
    throw 'Afwijkende officiële controlesom voor rust-src.'
}
Add-RustSource $src $url $checksum
Add-RustSource 'COPYRIGHT' "https://raw.githubusercontent.com/rust-lang/rust/$commit/COPYRIGHT" '172020dbfd5b53a226dfde77616190a48dcff519b0bc0e6deb91a8450782c4af'
Add-SourceFile 'rust/LICENSE-APACHE' "$Root\licenses\rust-apache.txt" '62c7a1e35f56406896d7aa7ca52d0cc0d272ac022b5d2796e7d6905db8a3636a'
Add-SourceFile 'rust/LICENSE-MIT' "$Root\licenses\rust-mit.txt" 'b71bd43a069ca0641a9ecfe585ca7b3c53b5cc1608f8b68321168698e28b5ea1'
Add-SourceFile 'rust/COPYRIGHT-library.html' "$sysroot\share\doc\rust\COPYRIGHT-library.html" '6ff267b906703be75054cd9148037ad347f3afa78f189108e60bd9933a0e3766'
$versions = [ordered]@{
    product=$product;version=$version;target=$target;rust=$rust;rustCommit=$commit
    rustSource=$url;rustSourceSha256=$checksum;crateCount=$inventory.Count;crates=$inventory
}
Add-SourceText 'versies.json' ($versions | ConvertTo-Json -Depth 6)
Add-SourceText 'bijlagen.txt' ((@('Pad in het bronpakket | bytes | licentie volgens Cargo.toml') + $assets.ToArray()) -join [char]10)
$readme = @"
# $product $version · Rust-bronnen voor Windows x64

Deze ZIP hoort bij de broncode van $product $version. De selectie omvat de 343 externe pakketten die Cargo voor $target rapporteert, inclusief eventueel gebruikte bouw- en testafhankelijkheden. De overige doelplatforms in Cargo.lock vallen buiten dit pakket.

## Inhoud en controle

* versies.json vermeldt alle versies, pakketlicenties, downloadlocaties en originele SHA-256-waarden. De waarden van de 343 oorspronkelijke crates zijn bij het samenstellen vergeleken met Cargo.lock.
* crates/ bevat 342 oorspronkelijke, ongewijzigde crates.io-archieven. Het zijn gzip-gecomprimeerde tarbestanden. Bekijk de inhoud bijvoorbeeld met tar.exe -tf crates/eframe-0.33.3.crate en pak een archief in een lege map uit met tar.exe -xf.
* bronmap/$special/ bevat alle oorspronkelijke bronbestanden en de licentie van die crate. Alleen de omslagillustratie van Amy Wibowo uit res/ is weggelaten omdat afzonderlijke toestemming voor die illustratie onduidelijk is. Die afbeelding is uitsluitend een README-bijlage. De code bleef identiek. Het extra bestand .cargo-checksum.json vermeldt de hashes van de behouden bestanden en van de oorspronkelijke crate.
* rust/$src is de officiële standaardbibliotheek voor Rust $rust van $url. De officiële SHA-256 staat ernaast. Pak uit met tar.exe -xf rust/$src om library/std, library/core en de andere bibliotheekbronnen te bekijken. De licenties van Rust en het gedetailleerde overzicht COPYRIGHT-library.html staan eveneens in rust/.
* SHA256SUMS.txt dekt alle geleverde bestanden behalve het overzicht zelf. Vergelijk met Get-FileHash -Algorithm SHA256. Bij het maken van de ZIP is ieder bestand vanuit de voltooide ZIP opnieuw gelezen en gecontroleerd.

## Bouwen en licenties

Gebruik de projectbroncode van dezelfde versie en volg de instructies in docs/RELEASE.md. De reguliere bouw gebruikt Cargo.lock en de originele crates.io-pakketten. De ZIP levert de bijbehorende broncode en vervangt geen volledige Cargo-installatie of lokale registerindex. De selectie is herhaalbaar met cargo metadata --format-version 1 --locked --filter-platform $target. De opdracht scripts/source-rust.ps1 -Offline maakt dit pakket opnieuw vanuit een gevulde cache.

De licenties van de oorspronkelijke pakketten blijven gelden. Raadpleeg licenties/rust.txt en de licentie- en auteursrechtbestanden in de pakketten. bijlagen.txt inventariseert onder meer lettertypen, afbeeldingen, voorgecompileerde bestanden en geselecteerde testgegevens. De pakketlicentie is daar overgenomen uit Cargo.toml. Aanvullende aanduidingen in de originele bestanden blijven gelden.

* epaint_default_fonts 0.33.3 levert Hack, Noto Emoji, Ubuntu Light en emoji-icon-font. De licentieteksten staan in de map fonts van die crate en in het licentieoverzicht. Ook de testfonts van ttf-parser blijven in hun oorspronkelijke pakket.
* libloading 0.8.9 bevat twee DLL's voor de eigen tests onder de ISC-licentie. ring 0.17.14 bevat vooraf gegenereerde objectbestanden, broncode en licenties voor de verschillende onderdelen. windows_x86_64_msvc 0.52.6 bevat een Windows-importbibliotheek onder MIT of Apache-2.0. De bestanden blijven in hun originele archief.
* Bestanden voor documentatie en tests, waaronder voorbeeldsleutels van upstream-projecten, horen bij de bronpakketten. De videohulpmiddelen, downloadarchieven daarvan en NSIS worden hier niet meegeleverd.
"@
Add-SourceText 'LEESMIJ.md' $readme
$lines = foreach ($name in $entries.Keys) { "$($entries[$name])  $name" }
Add-SourceText 'SHA256SUMS.txt' (($lines -join [char]10) + [char]10)

$zip = [IO.Compression.ZipFile]::Open($pending,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($name in $entries.Keys) {
        $level = if ($name.EndsWith('.crate') -or $name.EndsWith('.xz')) {
            [IO.Compression.CompressionLevel]::NoCompression
        } else { [IO.Compression.CompressionLevel]::Optimal }
        $entry = $zip.CreateEntry($name,$level)
        $entry.LastWriteTime = [DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
        $inputFile = [IO.File]::OpenRead($payload[$name])
        $outputFile = $entry.Open()
        try { $inputFile.CopyTo($outputFile) }
        finally { $outputFile.Dispose(); $inputFile.Dispose() }
    }
} finally { $zip.Dispose() }
$zip = [IO.Compression.ZipFile]::OpenRead($pending)
try {
    if ($zip.Entries.Count -ne $entries.Count) { throw 'Onverwacht aantal ZIP-bestanden.' }
    foreach ($name in $entries.Keys) {
        $entry = $zip.GetEntry($name)
        if (!$entry) { throw "Bestand ontbreekt in ZIP: $name." }
        $stream = $entry.Open()
        try { $actual = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)) }
        finally { $stream.Dispose() }
        if ($actual -ne $entries[$name]) { throw "Verkeerde hash na comprimeren voor $name." }
    }
} finally { $zip.Dispose() }
[IO.File]::Move($pending,$archive,$true)
Write-Host "$filename · $($packages.Count) crates · $($entries.Count) ZIP-bestanden · $((Get-Item -LiteralPath $archive).Length) bytes"
Write-Host "SHA-256 $((Get-FileHash -LiteralPath $archive).Hash.ToLowerInvariant())"
