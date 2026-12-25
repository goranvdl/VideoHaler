# Uitsluitend synthetische testbeelden en een sinus van 440 Hz, geen externe media.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tools,
    [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'
$encoder = (Resolve-Path -LiteralPath (Join-Path $Tools 'ffmpeg.exe')).Path
if (-not (Test-Path -LiteralPath $Out)) {
    New-Item -ItemType Directory -Path $Out | Out-Null
}
$Out = (Resolve-Path -LiteralPath $Out).Path
if (Get-ChildItem -LiteralPath $Out -Force) {
    throw 'Kies voor de testmedia een lege map.'
}
function New-TestClip([string]$Name, [string[]]$Options) {
    & $encoder -nostdin -hide_banner -loglevel error -n @Options (Join-Path $Out $Name)
    if ($LASTEXITCODE -ne 0) { throw "FFmpeg kon $Name niet maken." }
}
$audio = @('-f','lavfi','-i','sine=frequency=440:sample_rate=48000:duration=2')
$aac = @('-c:a','aac','-b:a','128k')
$avc = @('-c:v','libx264','-preset','ultrafast','-pix_fmt','yuv420p')
$pattern = @('-f','lavfi','-i','testsrc2=size=640x360:rate=25:duration=2')
New-TestClip 'clip.mp4' ($pattern + $audio + $avc + $aac + @('-movflags','+faststart'))
New-TestClip 'stil.mp4' ($pattern + $avc + @('-an'))
New-TestClip 'kopie.mkv' ($pattern + $audio + @('-c:v','ffv1') + $aac)
New-TestClip 'verticaal.mp4' (@('-f','lavfi','-i','testsrc2=size=720x1280:rate=5:duration=2') + $audio + $avc + $aac)
New-TestClip 'toon.m4a' ($audio + $aac)
New-TestClip 'hd.mp4' (@('-f','lavfi','-i','color=red:size=1920x1080:rate=5:duration=2') + $avc)
New-TestClip 'hq.mp4' @('-f','lavfi','-i','color=blue:size=3840x2160:rate=5:duration=2',
    '-c:v','libx265','-preset','ultrafast','-x265-params','pools=2:log-level=error','-tag:v','hvc1')
$dash = @'
<?xml version="1.0" encoding="UTF-8"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT2S" minBufferTime="PT1S" profiles="urn:mpeg:dash:profile:isoff-on-demand:2011">
  <Period duration="PT2S">
    <AdaptationSet mimeType="video/mp4" contentType="video">
      <Representation id="1080" width="1920" height="1080" frameRate="5" bandwidth="2000000" codecs="avc1.42c028"><BaseURL>hd.mp4</BaseURL></Representation>
      <Representation id="2160" width="3840" height="2160" frameRate="5" bandwidth="4000000" codecs="hvc1.1.6.L150.B0"><BaseURL>hq.mp4</BaseURL></Representation>
    </AdaptationSet>
    <AdaptationSet mimeType="audio/mp4" contentType="audio">
      <Representation id="toon" audioSamplingRate="48000" bandwidth="128000" codecs="mp4a.40.2"><BaseURL>toon.m4a</BaseURL></Representation>
    </AdaptationSet>
  </Period>
</MPD>
'@
Set-Content -LiteralPath (Join-Path $Out 'test.mpd') -Value $dash -Encoding utf8NoBOM
Set-Content -LiteralPath (Join-Path $Out 'live.mpd') -Value ($dash.Replace('type="static"','type="dynamic"')) -Encoding utf8NoBOM
Set-Content -LiteralPath (Join-Path $Out 'ongeldig.mp4') -Value 'Dit is geen video.' -Encoding ascii
New-Item -ItemType File -Path (Join-Path $Out 'leeg.mp4') | Out-Null
