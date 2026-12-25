#requires -Version 7.4
# Compact bronarchief met alleen projectbestanden, zonder persoonlijke opdracht of bouwcache.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$manifest=Get-Content -Raw -LiteralPath "$root\Cargo.toml"
if($manifest -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"'){throw 'Versie ontbreekt'}
$version=$Matches[1]
if($manifest -notmatch '(?m)^product = "([A-Za-z0-9]+)"'){throw 'Productnaam ontbreekt'}
$product=$Matches[1]
$name="$product-Broncode-$version.zip"
$include=@('.cargo','.github','assets','docs','examples','installer','licenses','scripts','src','tests','dist\proef','dist\screenshots')
# Het externe controlebestand bevat de hash van deze zip en blijft erbuiten.
$files=@('LICENSE','.gitattributes','.gitignore','build.rs','Cargo.lock','Cargo.toml','rust-toolchain.toml','README.md','THIRD_PARTY_NOTICES.md','dist\TESTVERSLAG.md','dist\BUILD.md','dist\versions.json')
$privateImages=@('04-instellingen.jpg','13-donker.jpg','17-proefmap.jpg')
foreach($part in $include){
    foreach($item in Get-ChildItem -File -Recurse -Force -LiteralPath "$root\$part"){
        $path=[IO.Path]::GetRelativePath($root,$item.FullName)
        if ($part -eq 'dist\screenshots' -and $item.Name -in $privateImages) {continue}
        if ($path -match '(^|\\)\.\.(\\|$)|\.exe$|\.dll$|\.pyc$' -or $item.LinkType){throw "Onverwacht bestand $path"}
        $files+=$path
    }
}
$temp=Join-Path $root "dist\$name.part"
$zip=[IO.Compression.ZipFile]::Open($temp,'Create')
try{
    foreach($file in $files){
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$root\$file",$file.Replace('\','/'))
    }
}finally{$zip.Dispose()}
$check=[IO.Compression.ZipFile]::OpenRead($temp)
try{
    if($check.Entries.Count -ne $files.Count){throw 'Ontbrekende bronbestanden'}
    foreach($entry in $check.Entries){
        $stream=$entry.Open()
        try{
            if((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath "$root\$($entry.FullName)").Hash){throw "Archiefcontrole mislukt $($entry.FullName)"}
        }finally{$stream.Dispose()}
    }
}finally{$check.Dispose()}
[IO.File]::Move($temp,"$root\dist\$name",$true)
$result=Get-FileHash -LiteralPath "$root\dist\$name"
$sums="$root\dist\SHA256SUMS.txt"
$rustName="$product-Rust-bronnen-$version.zip"
$lines=@(Get-Content -LiteralPath $sums | Where-Object {
    ($_ -split '  ',2)[1] -notin @($name,'TESTVERSLAG.md',$rustName)
})
if (Test-Path -LiteralPath "$root\dist\$rustName") {
    $lines+="$((Get-FileHash -LiteralPath "$root\dist\$rustName").Hash.ToLowerInvariant())  $rustName"
}
$lines+="$($result.Hash.ToLowerInvariant())  $name"
$lines+="$((Get-FileHash -LiteralPath "$root\dist\TESTVERSLAG.md").Hash.ToLowerInvariant())  TESTVERSLAG.md"
$lines | Set-Content -LiteralPath $sums -Encoding ascii
$result
