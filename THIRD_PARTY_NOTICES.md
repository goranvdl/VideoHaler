# VideoHaler 1.1.0 · Licenties en herkomst

Copyright © 2026 goranvdl. De eigen code, het eigen pictogram, de bouwscripts en de eigen documentatie van VideoHaler vallen onder de GNU General Public License, versie 3 (SPDX `GPL-3.0-only`). Je mag deze onderdelen onder de voorwaarden van die licentie wijzigen en verspreiden. VideoHaler wordt zonder garantie aangeboden, voor zover de wet dat toestaat. De licentietekst staat in [LICENSE](https://github.com/goranvdl/VideoHaler/blob/v1.1.0/LICENSE) en na installatie in `licenses/VideoHaler-GPL-3.0.txt`.

De [uitgave van 1.1.0](https://github.com/goranvdl/VideoHaler/releases/tag/v1.1.0) biedt de broncode, de gebruikte Rust-pakketten en bouwinstructies naast de installer aan. Externe onderdelen behouden hun eigen auteursrechten en licenties. Namen en logo's van derden blijven van de respectieve rechthebbenden.

## In de openbare Windows-setup

| Onderdeel | Versie en meegeleverde informatie |
| --- | --- |
| VideoHaler | Rust 1.101.0 voor x86_64-pc-windows-msvc, inclusief egui/eframe 0.33.3. Het eigen pictogram komt uit `assets/icon.ps1`. |
| Rust en bibliotheken | De gebruikte versies staan in Cargo.lock. Zie `licenses/rust.txt` voor de inventaris, auteursrechtvermeldingen, lettertypen en licentieteksten. Daar kunnen ook ontwikkel- en testpakketten in staan. De teksten voor de Rust-runtime staan in `licenses/rust-apache.txt`, `licenses/rust-mit.txt` en `licenses/rust-std.html`. |
| Windows | Statische koppeling met de MSVC-runtime in de geoptimaliseerde build. Er worden geen aparte ontwikkelhulpmiddelen of Windows-systeembibliotheken geïnstalleerd. |
| [NSIS Unicode 3.13](https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/) | Installatie en verwijdering via Modern UI 2 met zlib-compressie. Zie `licenses/nsis.txt` voor de voorwaarden en uitzonderingen. |

## Door de gebruiker opgehaalde hulpmiddelen

De openbare installer bevat geen van de vier onderstaande uitvoerbare bestanden. Bij de eerste start kun je de officiële bestanden via GitHub ophalen of ze uit een lokale map kiezen. Het programma controleert de vaste SHA-256-waarden en voor yt-dlp ook de ondertekende lijst. De hulpmiddelen blijven zelfstandige processen. De downloadlocaties en verificatiegegevens staan in [toolchain.json](https://github.com/goranvdl/VideoHaler/blob/v1.1.0/installer/toolchain.json). De losse licentieteksten zijn ook offline beschikbaar in de map `licenses`.

| Onderdeel | Basisversie en voorwaarden |
| --- | --- |
| [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12) | 2026.12.12. Volgens [yt-dlp](https://github.com/yt-dlp/yt-dlp#licensing) valt de zelfstandige Windows-bundel onder GPLv3 of later. De eigen yt-dlp-bron gebruikt Unlicense. De basisversie bevat o.a. CPython 3.14.11 en yt-dlp-ejs 0.9.0. Zie `yt-dlp.txt`, `yt-dlp-components.txt` en `ffmpeg-gpl3.txt`. Eventuele latere updates komen rechtstreeks van yt-dlp. |
| [FFmpeg en FFprobe](https://github.com/GyanD/codexffmpeg/releases/tag/9.1) | Gyan 9.1 essentials, GPLv3 volgens [de bouwer](https://www.gyan.dev/ffmpeg/builds/). Zie `ffmpeg-gpl3.txt`, `ffmpeg-build.txt` en `ffmpeg-libraries.txt`. De [bronrevisie](https://github.com/FFmpeg/FFmpeg/commit/74e4393595) gebruikt onder meer FreeType, x264 en x265. De build bevat materiaal gebaseerd op het werk van de Independent JPEG Group. VideoHaler wijzigt de JPEG-code niet. |
| [Deno](https://github.com/denoland/deno/releases/tag/v2.9.10) | 2.9.10 voor x86_64-pc-windows-msvc, MIT. De runtime bevat V8 15.8.62.23-rusty en TypeScript 6.0.3. Zie `deno.md`, `v8.txt` en `typescript.txt`. |

## Zelf een bundel maken

Het bouwscript ondersteunt ook een plaatselijke offlinebundel met de vier externe programma's. De voorwaarden voor het zelf verspreiden van zo'n bundel vragen om een aparte beoordeling, met name van de bijbehorende broncode en bouwscripts van de specifieke externe binaries, hun afhankelijkheden en eventuele codecpatenten. Zie [releasebeheer](https://github.com/goranvdl/VideoHaler/blob/v1.1.0/docs/RELEASE.md).
