# Genereer de inventaris vanuit de daadwerkelijk geselecteerde Windows-crates.
. "$PSScriptRoot\release-common.ps1"
$meta = cargo metadata --format-version 1 --locked --filter-platform $Pinned.target --manifest-path "$Root\Cargo.toml"
if ($LASTEXITCODE) { throw 'De pakketlijst kon niet worden vastgesteld.' }
$packages = ($meta | ConvertFrom-Json).packages | Where-Object source | Sort-Object name,version
$inventory = [Text.StringBuilder]::new()
$licenses = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
$source = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)

function Add-NoticeText([string]$Name, [string]$Text) {
    $text = $Text.Replace("`r`n","`n").Trim()
    if (!$text) { throw "Lege licentietekst in $Name." }
    if (!$licenses.Contains($text)) {
        $licenses[$text] = ($licenses.Count+1).ToString('D3')
        $source[$text] = $Name
    }
    $licenses[$text]
}

# Deze bronbestanden bevatten voorwaarden die niet in de pakketlicentie staan.
# Kopieer alleen het relevante commentaar en stop bij gewijzigde kopteksten.
$headers = @{
    'crypto-primes' = @{ 'src/hazmat/libm.rs' = '(?s)/\*\s*\* =+\s*\* Copyright .*?Sun Microsystems.*?\*/' }
    'futures-channel' = @{ 'src/mpsc/queue.rs' = '(?s)^/\* Copyright .*?Dmitry Vyukov.*?\*/' }
    'image' = @{ 'src/codecs/jpeg/transform.rs' = '(?s)^/\*.*?Independent JPEG Group.*?\*/' }
    'khronos_api' = @{
        'api_egl/api/egl.xml' = '(?s)<!--\s*Copyright .*?The Khronos Group.*?-->'
        'api/xml/wgl.xml' = '(?s)<comment>\s*Copyright .*?The Khronos Group.*?limitations under the License\.'
    }
    'utf8_iter' = @{ 'src/indices.rs' = '(?m)\A(?://[^\n]*\n)+' }
}
$nested = @{
    'ring' = @('third_party/fiat/LICENSE','src/polyfill/once_cell/LICENSE-APACHE','src/polyfill/once_cell/LICENSE-MIT')
    'tracing-core' = @('src/spin/LICENSE')
}

function Get-SourceNoticeIds([string]$Package, [string]$Directory) {
    if ($headers.ContainsKey($Package)) {
        foreach ($relative in $headers[$Package].Keys | Sort-Object) {
            $content = [IO.File]::ReadAllText((Join-Path $Directory $relative))
            $match = [regex]::Match($content,$headers[$Package][$relative])
            if (!$match.Success) { throw "Controleer de bronvermelding voor $Package/$relative." }
            Add-NoticeText "$Package/$relative" $match.Value
        }
    }
    if ($Package -eq 'image') {
        Add-NoticeText 'Independent JPEG Group' 'This software is based in part on the work of the Independent JPEG Group.'
    }
    # ISC- en BSD-licenties in de koppen verschillen per auteur en jaartal.
    # Houd elke unieke tekst één keer en sla geen broncode of lokale paden op.
    if ($Package -in 'ring','rustls-webpki','untrusted','moxcms','pxfm') {
        $paths = [IO.Directory]::EnumerateFiles($Directory,'*',[IO.SearchOption]::AllDirectories)
        $paths = $paths | Where-Object { $_ -match '\.(rs|c|h|inl)$' } | Sort-Object
        foreach ($path in $paths) {
            $content = [IO.File]::ReadAllText($path)
            $header = [regex]::Match($content,'(?s)\A(?:/\*.*?\*/|(?://[^\n]*\n)+)').Value
            if ($header -match 'Copyright' -and $header -match 'Permission to use|Redistribution and use') {
                Add-NoticeText "$Package/$([IO.Path]::GetRelativePath($Directory,$path).Replace('\','/'))" $header
            }
        }
    }
}

[void]$inventory.AppendLine("Rust $($Pinned.rust) | $($Pinned.target) | Cargo.lock")
[void]$inventory.AppendLine("Ook bouw- en testafhankelijkheden kunnen in de lijst voorkomen. De teksten staan onder de inventaris.`n")
foreach ($pkg in $packages) {
    $dir = Split-Path $pkg.manifest_path
    $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)')
    if (Test-Path -LiteralPath "$dir\LICENSES" -PathType Container) {
        $files += @(Get-ChildItem -LiteralPath "$dir\LICENSES" -File)
    }
    if ($pkg.name -eq 'epaint_default_fonts') {
        if ($pkg.version -ne '0.33.3') { throw 'Controleer de lettertypevermeldingen in licenses/epaint-fonts.txt.' }
        $files += @(Get-Item -LiteralPath "$Root\licenses\epaint-fonts.txt")
        $files += @(Get-ChildItem -LiteralPath "$dir\fonts" -File -Filter '*.txt')
    }
    if (!$files -or $pkg.name -eq 'epaint_default_fonts') {
        $prefix = switch -Regex ($pkg.name) {
            '^(egui|emath|ecolor|eframe|epaint)' { 'egui'; break }
            '^accesskit_' { 'accesskit_winit'; break }
            default { $pkg.name }
        }
        $files += @(Get-ChildItem -LiteralPath "$Root\licenses" -Filter "$prefix-LICENSE*.txt" -File)
    }
    if (!$files) { throw "Controleer licenties van $($pkg.name) $($pkg.version)." }
    $files += @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(COPYRIGHT|ACKNOWLEDGE?MENTS?|CREDITS?|CONTRIBUTORS?|AUTHORS?)(\.|$)')
    if ($nested.ContainsKey($pkg.name)) {
        foreach ($relative in $nested[$pkg.name]) {
            $files += @(Get-Item -LiteralPath (Join-Path $dir $relative))
        }
    }
    $ids = @(
        foreach ($file in $files | Sort-Object Name,FullName) {
            $label = if ($file.FullName.StartsWith($dir)) {
                [IO.Path]::GetRelativePath($dir,$file.FullName).Replace('\','/')
            } else { $file.Name }
            Add-NoticeText $label ([IO.File]::ReadAllText($file.FullName))
        }
        Get-SourceNoticeIds $pkg.name $dir
    ) | Sort-Object -Unique
    [void]$inventory.AppendLine("$($pkg.name) $($pkg.version) | $($pkg.license) | $($pkg.repository) | $($ids -join ', ')")
}
foreach ($entry in $licenses.GetEnumerator()) {
    [void]$inventory.AppendLine('')
    [void]$inventory.AppendLine("==== $($entry.Value) | $($source[$entry.Key]) ====")
    [void]$inventory.AppendLine($entry.Key)
}
[IO.File]::WriteAllText("$Root\licenses\rust.txt",$inventory.ToString())
Write-Host "$($packages.Count) Rust-pakketten, $($licenses.Count) verschillende teksten."
