# Genereer de inventaris vanuit de daadwerkelijk geselecteerde Windows-crates.
. "$PSScriptRoot\release-common.ps1"
$meta = cargo metadata --format-version 1 --locked --filter-platform $Pinned.target --manifest-path "$Root\Cargo.toml"
if ($LASTEXITCODE) { throw 'De pakketlijst kon niet worden vastgesteld.' }
$packages = ($meta | ConvertFrom-Json).packages | Where-Object source | Sort-Object name,version
$inventory = [Text.StringBuilder]::new()
$licenses = [ordered]@{}
$source = [ordered]@{}
[void]$inventory.AppendLine("Rust $($Pinned.rust) | $($Pinned.target) | Cargo.lock")
[void]$inventory.AppendLine("Ook bouw- en testafhankelijkheden kunnen in de lijst voorkomen. De teksten staan onder de inventaris.`n")
foreach ($pkg in $packages) {
    $dir = Split-Path $pkg.manifest_path
    $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)')
    if (Test-Path -LiteralPath "$dir\LICENSES" -PathType Container) {
        $files += @(Get-ChildItem -LiteralPath "$dir\LICENSES" -File)
    }
    if ($pkg.name -eq 'epaint_default_fonts') {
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
    $ids = foreach ($file in $files | Sort-Object Name) {
        $text = [IO.File]::ReadAllText($file.FullName).Replace("`r`n","`n").Trim()
        if (!$licenses.Contains($text)) {
            $id = ($licenses.Count+1).ToString('D3')
            $licenses[$text] = $id
            $source[$text] = $file.Name
        }
        $licenses[$text]
    }
    [void]$inventory.AppendLine("$($pkg.name) $($pkg.version) | $($pkg.license) | $($pkg.repository) | $($ids -join ', ')")
}
foreach ($entry in $licenses.GetEnumerator()) {
    [void]$inventory.AppendLine('')
    [void]$inventory.AppendLine("==== $($entry.Value) | $($source[$entry.Key]) ====")
    [void]$inventory.AppendLine($entry.Key)
}
[IO.File]::WriteAllText("$Root\licenses\rust.txt",$inventory.ToString())
Write-Host "$($packages.Count) Rust-pakketten, $($licenses.Count) verschillende teksten."
