# Meegeleverde software

Dit is een persoonlijke testbuild. Voor de eigen VideoHaler-code en het eigen pictogram is geen gebruiks- of distributielicentie toegekend. De onderstaande onderdelen behouden hun eigen voorwaarden.

| Onderdeel | Versie en herkomst | Lokale teksten en aandachtspunten |
|---|---|---|
| yt-dlp.exe, Windows x64 | [2026.12.12](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12) | De [PyInstaller-combinatie](https://github.com/yt-dlp/yt-dlp/blob/2026.12.12/README.md#licensing) valt onder GPLv3 of later. De eigen yt-dlp-bron gebruikt Unlicense. Zie licenses/yt-dlp.txt, licenses/yt-dlp-components.txt en licenses/ffmpeg-gpl3.txt. De componentenlijst bevat onder meer Python en de EJS-afhankelijkheden. |
| FFmpeg en FFprobe | [Gyan 9.1 essentials](https://github.com/GyanD/codexffmpeg/releases/tag/9.1) | GPL versie 3 volgens de bouwer. Zie licenses/ffmpeg-gpl3.txt en licenses/ffmpeg-build.txt, inclusief externe bibliotheken en [upstream bronrevisie](https://github.com/FFmpeg/FFmpeg/commit/74e4393595). |
| Deno | [v2.9.10 x86_64-pc-windows-msvc](https://github.com/denoland/deno/releases/tag/v2.9.10) | MIT, licenses/deno.md. De runtime bevat V8 15.8.62.23-rusty en TypeScript 6.0.3. |
| NSIS Unicode met Modern UI 2 | [3.13](https://sourceforge.net/projects/nsis/files/NSIS%203/3.13/) | Alleen de installatie- en verwijdercode en gebruikte plug-ins gaan mee. Zie licenses/nsis.txt voor zlib en uitzonderingen. |
| Rust en crates | Rust 1.101.0 en de versiegebonden Cargo.lock | Zie licenses/rust.txt voor de inventaris, afhankelijkheden, licenties en grafische middelen van egui. |
| Windows | Windows 11 systeemcomponenten | De app gebruikt een statische MSVC-runtime. Er worden geen aparte systeembibliotheken geïnstalleerd. |

De FFmpeg-build bevat materiaal gebaseerd op het werk van de Independent JPEG Group. VideoHaler heeft geen wijzigingen aangebracht aan de JPEG-code. Zie ook licenses/ffmpeg-libraries.txt voor de externe bibliotheken, waaronder FreeType, x264 en x265. De [bouwer](https://www.gyan.dev/ffmpeg/builds/) vermeldt de gekoppelde bibliotheken en configuratie. Het eigen producticoon is lokaal getekend in assets/icon.ps1.

De geteste yt-dlp-uitgave bevat CPython 3.14.11 en yt-dlp-ejs 0.9.0. Deno gebruikt V8 en TypeScript. Lokale teksten staan in licenses/v8.txt en licenses/typescript.txt. Zie ook licenses/rust-apache.txt en licenses/rust-mit.txt voor de Rust-runtime.

## Voor verspreiding

De losse programma's zijn ongewijzigd en worden als afzonderlijke processen gebruikt. Dit pakket is niet vrijgegeven voor herdistributie. Verzamel eerst de volledige bij deze binaries horende broncode, inclusief bouwrecepten, patches, gekoppelde bibliotheken en de onderdelen van de Python- en Deno-bundels. Controleer daarnaast de voorwaarden van de MSVC-runtime en codecs. De lokale licentieteksten en links alleen zijn geen garantie dat aan alle distributievoorwaarden is voldaan. De beheerhandleiding in docs/RELEASE.md beschrijft de controles en de broncodebundel.
