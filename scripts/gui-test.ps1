#requires -Version 7.4
# Start de geïnstalleerde GUI met een afzonderlijk profiel en zelfgemaakte media.
param([Parameter(Mandatory)][string]$Setup,[switch]$InteractiveRemoval)
$ErrorActionPreference='Stop'
if(Test-Path -LiteralPath 'HKCU:\Software\VideoHalerInstallerTest'){throw 'Rond eerst de andere installatieproef af.'}
$root=Join-Path ([IO.Path]::GetTempPath()) ("VH-venster-"+[guid]::NewGuid().ToString('N').Substring(0,8))
New-Item -ItemType Directory -Path "$root\local\VideoHaler","$root\Downloads" | Out-Null
New-Item -ItemType File -Path "$root\.videohaler-installtest" | Out-Null
$setupProc=Start-Process -FilePath $Setup -ArgumentList "/S /TESTDIR=""$root""" -WindowStyle Hidden -Wait -PassThru
if ($setupProc.ExitCode) {throw "Setup mislukt ($($setupProc.ExitCode))"}
$app="$root\program\VideoHaler.exe"
$generator = "$root\program\tools"
if (!(Test-Path -LiteralPath "$generator\ffmpeg.exe")) {
    # Openbare versie. Gebruik de bouwmachine alleen voor het testpatroon.
    $generator = Join-Path (Split-Path $PSScriptRoot) 'tools'
    $pinned = Get-Content "$PSScriptRoot\..\installer\hashes.json" -Raw | ConvertFrom-Json
    if ((Get-FileHash "$generator\ffmpeg.exe").Hash -ne $pinned.'ffmpeg.exe') { throw 'Onbekende testgenerator.' }
}
& "$PSScriptRoot\media-fixtures.ps1" -Tools $generator -Out "$root\bron"
@{schema=1;output=@{folder="$root\Downloads";mode='Video';limit=$null};auto_update=$false}|ConvertTo-Json|Set-Content "$root\local\VideoHaler\settings.json"
$server=Start-Process -FilePath (Get-Command python.exe).Source -WindowStyle Hidden -PassThru -ArgumentList "-I ""$PSScriptRoot\..\tests\local_server.py"" ""$root\bron"""
try{
    for($i=0;$i -lt 60 -and !(Test-Path "$root\bron\url.txt");$i++){Start-Sleep -Milliseconds 100}
    $url=Get-Content "$root\bron\url.txt"
    Write-Output "Testmap $root"
    Write-Output "Testlink $url"
    $info=[Diagnostics.ProcessStartInfo]::new($app)
    $info.UseShellExecute=$false
    $info.WorkingDirectory="$root\program"
    $info.Environment['PATH']="$env:WINDIR\system32"
    $info.Environment['LOCALAPPDATA']="$root\local"
    $gui=[Diagnostics.Process]::Start($info)
    $gui.WaitForExit()
    if($gui.ExitCode){throw "GUI-fout $($gui.ExitCode)"}
    $files=@(Get-ChildItem -LiteralPath "$root\Downloads" -File)
    if(!$files.Count){throw 'Geen media in de testmap'}
    foreach($f in $files){
        Get-FileHash $f.FullName | Format-List
        & "$root\program\tools\ffprobe.exe" -v error -show_entries stream=codec_type,codec_name,width,height -of json $f.FullName
        if($LASTEXITCODE){throw 'FFprobe mislukt'}
        & "$root\program\tools\ffmpeg.exe" -v error -xerror -nostdin -i $f.FullName -f null -
        if($LASTEXITCODE){throw 'Decoderen mislukt'}
    }
}finally{
    if(!$server.HasExited){$server.Kill();$server.WaitForExit()}
    $unknown=Join-Path $root 'program\bewaren.txt'
    Set-Content -LiteralPath $unknown -Value 'Onbekend proefbestand, mag niet worden gewist.'
    # De gemarkeerde NSIS-proef gebruikt data als eigen voorkeurenmap.
    New-Item -ItemType Directory -Force -Path "$root\data" | Out-Null
    Copy-Item -LiteralPath "$root\local\VideoHaler\settings.json" -Destination "$root\data\settings.json"
    $saved=@{}
    $paths=@($unknown,"$root\data\settings.json") + @(Get-ChildItem -LiteralPath "$root\Downloads" -File | Select-Object -ExpandProperty FullName)
    foreach($path in $paths){ $saved[$path]=(Get-FileHash -LiteralPath $path).Hash }
    if($InteractiveRemoval){
        $un=Start-Process -FilePath "$root\program\Uninstall.exe" -Wait -PassThru
    }else{
        $un=Start-Process -FilePath "$root\program\Uninstall.exe" -ArgumentList '/S' -Wait -WindowStyle Hidden -PassThru
    }
    if($un.ExitCode){throw 'De-installatie mislukt'}
    if((Test-Path -LiteralPath $app) -or (Test-Path -LiteralPath 'HKCU:\Software\VideoHalerInstallerTest') -or (Test-Path -LiteralPath "$root\start\VideoHaler.lnk")){throw 'De-installatie niet voltooid'}
    foreach($path in $paths){
        if((Get-FileHash -LiteralPath $path).Hash -ne $saved[$path]){throw 'Testbestand gewijzigd'}
        Write-Output "Bewaard $([IO.Path]::GetFileName($path)) $($saved[$path])"
    }
}
