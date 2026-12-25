<p align="center">
  <img src="assets/VideoHaler.png" alt="" width="76">
</p>

<h1 align="center">VideoHaler</h1>

<p align="center">
  Save a video or just its audio on Windows. Paste a link and follow the download in your queue.
</p>

<p align="center">
  <strong><a href="https://github.com/goranvdl/VideoHaler/releases/download/v1.1.0/VideoHaler-Setup-1.1.0-x64.exe">Download for Windows 11 x64</a></strong> ·
  <a href="https://github.com/goranvdl/VideoHaler/releases/tag/v1.1.0">Release 1.1.0</a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="docs/GEBRUIK.md">Nederlandse handleiding</a>
</p>

<p align="center">
  <img src="dist/screenshots/22-main-en.jpg" alt="VideoHaler in English with video and audio options" width="680">
</p>

## Get started

1. **[Download VideoHaler 1.1.0](https://github.com/goranvdl/VideoHaler/releases/download/v1.1.0/VideoHaler-Setup-1.1.0-x64.exe)** and check the file as described below. Run the installer and leave **Launch VideoHaler** selected. You can install for your own Windows account without administrator rights.
2. **Choose a language.** English is the default. Select **Nederlands** on first launch or switch later in **Settings → Appearance**. VideoHaler remembers your choice.
3. **Click Install all tools.** VideoHaler downloads and verifies yt-dlp, Deno, FFmpeg and FFprobe from their upstream releases on GitHub, then installs them together. Allow about 187 MB of downloads and 600 MB of disk space. No separate installers, GitHub account or Python setup are needed. [Offline installation](docs/GUIDE.md#offline-installation) is available too.
4. **Paste a link** with <kbd>Ctrl</kbd> + <kbd>V</kbd>. By default, the download starts immediately. Choose **Audio only** before pasting to save just the soundtrack. When the task says **Completed**, click **Open file** or **Show in File Explorer**.

> [!IMPORTANT]
> This public preview is unsigned. Windows may show an unknown publisher warning. Check the source and SHA-256 before running the installer. Stop if the checksum differs.

<details>
<summary><strong>Verify the downloaded installer in PowerShell</strong></summary>

Run these lines in the folder containing the installer. The result should be `True`.

```powershell
$file = 'VideoHaler-Setup-1.1.0-x64.exe'
$expected = '85263d3ae3b306563661fac44274fce537f3ba061c7750335b137e11ea5d4340'
(Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash -eq $expected
```

[Checksums for all release files](dist/SHA256SUMS.txt)

</details>

## Aan de slag

1. **[Download de Windows-setup](https://github.com/goranvdl/VideoHaler/releases/download/v1.1.0/VideoHaler-Setup-1.1.0-x64.exe)**. Deze testversie is niet digitaal ondertekend. Controleer de SHA-256 met het PowerShell-voorbeeld hierboven. Open het bestand alleen als de herkomst klopt en de uitkomst `True` is.
2. Laat **Launch VideoHaler** aangevinkt en kies na de installatie **Nederlands**. Je kunt later wisselen via **Settings → Appearance** of **Instellingen → Weergave**.
3. Klik op **Alle hulpmiddelen installeren**. De app downloadt, controleert en installeert alle vier de programma’s automatisch. Reken op circa 187 MB aan downloads en 600 MB vrije ruimte. [Offline installeren](docs/GEBRUIK.md#hulpmiddelen-offline-installeren) kan ook.
4. Kies **Video** of **Alleen audio** en plak een toegestane link met **Ctrl+V**. Je vindt het resultaat in **Downloads**. Zie de [Nederlandse handleiding](docs/GEBRUIK.md) voor de wachtrij, instellingen en [hulp bij problemen](docs/GEBRUIK.md#problemen-oplossen).

## Video and audio options

| Task | Where to start |
| --- | --- |
| Save the best available video | Keep **Best quality**. The app prefers MP4 and copies the video without re-encoding. Where needed, it can offer MKV. |
| Limit resolution | In **Settings → Downloads**, choose a limit of 720p, 1080p, 1440p or 2160p. Smaller videos retain their original resolution. |
| Extract audio | Choose **Audio only**. The default is M4A. MP3 and the original audio format are also available. |
| Download several videos | Paste one link per line and confirm the valid links. Two tasks run at once by default, configurable from one to four. |
| Check each link before downloading | Turn off **Start automatically on paste** and press **Enter** to start. |
| Repair the tools | Use **Settings → Maintenance → Repair tools…**. The app checks existing files and retrieves what it needs. |

## Privacy and supported links

Use links you have permission to download under the source site's terms. VideoHaler handles individual videos. Playlists, channels and live streams are outside its scope. Support depends on yt-dlp and changes over time. See the [test report](dist/TESTVERSLAG.md) for what was verified. YouTube, Vimeo and TikTok were not tested live.

The app does not import cookies or keep a download history. Media sites receive requests for the links you submit. Tool installation and optional yt-dlp update checks contact GitHub. See [privacy and removal](docs/GUIDE.md#privacy-and-removal).

## Build and test

VideoHaler uses Rust and egui. For a Windows x64 build, set up PowerShell 7.4+, MSVC C++ Build Tools, the Windows SDK, Git and the [pinned Rust toolchain](docs/RELEASE.md#eenmalig-op-de-bouwmachine). From the repository root in an x64 Developer PowerShell, run

```powershell
.\scripts\build-release.ps1 -Public
```

The script verifies the tool downloads and runs rustfmt, Clippy, tests, a release build, NSIS packaging and an isolated installation test. The first build requires internet access. The resulting setup appears in `dist\`. The [development guide](docs/ONTWIKKELEN.md), [release instructions](docs/RELEASE.md), [test protocol](docs/TESTEN.md) and [build results](dist/BUILD.md) are in Dutch.

## Versions and license

**1.1.0** introduces English and Dutch, persistent language selection and one-click tool installation. **1.0.0** was the original local bundle. The intermediate **1.0.1** build was never published. The Cargo package version determines the app version, Windows setup filename and release assets. Git tags use the same number prefixed by `v`.

VideoHaler is licensed under the [GNU General Public License version 3 only](LICENSE) (GPL-3.0-only), without warranty. The [release page](https://github.com/goranvdl/VideoHaler/releases/tag/v1.1.0) provides the installer, project source and matching Rust sources. Third-party components retain their [respective licenses](THIRD_PARTY_NOTICES.md).
