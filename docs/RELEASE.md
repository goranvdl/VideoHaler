# Windows-release en beheer

[Download de openbare versie 1.1.0](https://github.com/goranvdl/VideoHaler/releases/tag/v1.1.0). De openbare setup bevat VideoHaler, de eigen licentie en kennisgevingen. De gebruiker kiest in de app voor de originele downloads via GitHub of voor een [lokale map](GEBRUIK.md#hulpmiddelen-offline-installeren). Volg de [ontwikkelgids](ONTWIKKELEN.md) voor een snelle start of gebruik de stappen hieronder. Na de bouw kun je verder met de [gebruikershandleiding](GEBRUIK.md).

De bouwopdracht maakt een lokaal bestand. Er wordt niets automatisch gepubliceerd. De eerste build gebruikte Windows 11 x64, PowerShell 7.6.9, Rust 1.101.0, MSVC 14.44.35207, Windows SDK 10.0.26100.0 en NSIS 3.13 Unicode. De exacte binaire versies, controlesommen en importtabellen staan na een geslaagde build in `dist/versions.json`.

## Eenmalig op de bouwmachine

1. Installeer op Windows x64 PowerShell 7.4 of hoger, [Visual Studio Build Tools met C++ en een Windows SDK](https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html) en rustup. De installatie van de app zelf vereist geen van deze ontwikkelhulpmiddelen.
2. Start een x64 Developer PowerShell in de projectmap. Controleer `Get-Command cl.exe, link.exe, rc.exe, cargo, rustc`. De Windows-versie van curl moet aanwezig zijn. Gebruik voor het bronpakket ook Git.
3. Installeer de vastgelegde toolchain. Het project gebruikt stable voor dagelijks ontwikkelen. De release controleert de exacte versie uit `installer/toolchain.json`. Gebruik op een machine met meerdere toolchains expliciet de volgende instellingen.

```powershell
$pin = Get-Content .\installer\toolchain.json -Raw | ConvertFrom-Json
$env:RUSTUP_TOOLCHAIN = "$($pin.rust)-$($pin.target)"
rustup toolchain install $env:RUSTUP_TOOLCHAIN --profile minimal --component rustfmt --component clippy
```

Op de oorspronkelijke bouwmachine kan het script ook de gecontroleerde lokale `.cache/env.ps1` herkennen als Cargo ontbreekt. Dit bestand bevat uitsluitend lokale bouwpaden en hoort niet bij de bronuitgave. Bij een gewijzigde of verwijderde tijdelijke omgeving is de Developer PowerShell hierboven de duurzame route.

## Bouwen en controleren

```powershell
.\scripts\build-release.ps1 -Public
```

**Kies de juiste variant.** Met `-Public` levert het script de openbare Windows-setup zonder mediaprogramma’s. Zonder deze parameter maakt het een lokale bundel voor persoonlijk offlinegebruik met de vier programma’s. Beide schrijven dezelfde bestandsnaam. Controleer vóór uploaden dat in `dist/versions.json` de waarde van `buildClass` gelijk is aan `public-preview` en dat `bundledTools` op `false` staat. De schakelaar `-Offline` gaat uitsluitend over de downloadcache van de bouwmachine.

Het script stopt bij fouten, zet de vorige gelijknamige uitvoer apart onder `.cache/build-*/previous-*` en schrijft de nieuwe setup pas na de installatieproef naar `dist`. De bestandsnamen en versie volgen uit `Cargo.toml`. Automatische resultaten staan in `dist/BUILD.md`. Het afzonderlijke acceptatieverslag `dist/TESTVERSLAG.md` documenteert de oorspronkelijke proef en wordt bij opnieuw bouwen niet herschreven. De procedure omvat de volgende stappen.

- `scripts/get-tools.ps1` controleert SHA-256 vóór uitpakken, de originele ondertekende yt-dlp-lijst via `examples/verify.rs`, Authenticode van Deno, de PE-architectuur, DLL-importen, versies, Deno-code, FFmpeg-configuratie, muxers en encoders. Alleen verwachte archiefpaden worden uitgepakt. Een gewijzigde hash geeft een fout. Zet een beschadigd bestand na onderzoek apart om een schone download mogelijk te maken.
- De bouw voert `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` en `cargo build --release --locked --target x86_64-pc-windows-msvc` uit. De integratietests gebruiken synthetische media en een kortstondige loopbackserver. Afzonderlijke online controles zijn beschreven in [de uitleg over updates](../assets/keys/README.md).
- `scripts/notices.ps1` maakt een licentie-inventaris voor de Windows-afhankelijkheden. `scripts/package.ps1` stelt een expliciete bestandslijst samen. NSIS maakt zowel de installatie- als verwijdercode. `scripts/test-install.ps1` controleert een eerdere proefverpakking met dezelfde app, de bezetmelding, terugzetten bij een geblokkeerde wissel, reparatie, upgrade, herinstallatie, snelkoppelingen, register, stille verwijdering en hashes van een onbekend bestand, voorkeuren en testmedia.
- De app gebruikt statische MSVC-koppeling. Het bouwscript inventariseert reguliere en vertraagde imports. Dynamisch geladen onderdelen, ingebedde Python-DLL’s en grafische stuurprogramma’s vereisen aanvullend de proef op een schone machine.

Voor herhaling zonder extra downloads moeten de Cargo-cache, de vaste toolchain, de C++-omgeving en alle downloads uit `installer/toolchain.json` in `.cache` aanwezig zijn. Gebruik na een geslaagde bouw `.\scripts\build-release.ps1 -Public -Offline`. Windows moet de keten van Deno's Authenticode-certificaat kunnen valideren. De controle blijft ingeschakeld.

## Handmatig bouwen op GitHub

Met schrijfrechten kun je de [Windows-workflow](../.github/workflows/windows.yml) starten. Open [Actions → VideoHaler Windows x64](https://github.com/goranvdl/VideoHaler/actions/workflows/windows.yml), kies **Run workflow**, selecteer de gewenste branch en bevestig. Bekijk de controle- en testresultaten in het logboek van de run. In een openbare repository slaat de workflow het uploaden van de installer over. Alleen in een privérepository bewaart de workflow de setup en de bijbehorende controles zeven dagen als **VideoHaler-x64-intern** onder **Artifacts**. De workflow maakt geen release en wijzigt geen tags.

## Installatie, reparatie en herstel

De installatie begint in het Engels. Na de installatie staat de taalkeuze in het eerste scherm en onder **Settings → Appearance**. De verwijderwizard leest de taal uit de bewaarde voorkeuren.

Start als gewone gebruiker. Met de grafische [Modern UI 2](https://nsis.sourceforge.io/Docs/Modern%20UI%202/Readme.html) kan de gebruiker een bureaubladsnelkoppeling kiezen en na afloop starten. De vaste installatiemap is `%LOCALAPPDATA%\Programs\VideoHaler`. De 64-bit registersleutel is `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\VideoHaler`. Voer de setup opnieuw uit voor reparatie of een nieuwere versie. De setup pakt eerst uit binnen dezelfde map en zet vorige bestanden apart tot de wissel is gelukt. Bij een bestandsfout worden de oude bestanden teruggezet. Een stroomonderbreking tijdens hernoemen is geen geteste transactie. Bewaar in dat geval een eventuele herstelmap en voer de eerder gecontroleerde setup opnieuw uit.

```powershell
$setup = (Resolve-Path .\dist\VideoHaler-Setup-1.1.0-x64.exe).Path
$p = Start-Process -FilePath $setup -ArgumentList '/S' -Wait -PassThru
$p.ExitCode
```

Stil verwijderen kan als volgt. De [NSIS-verwijderaar](https://nsis.sourceforge.io/Docs/Chapter3.html) kan vanuit een tijdelijke kopie verder werken. Gebruik `Start-Process -Wait` voor de procesboom en controleer ook bestanden en registratie zoals in het testscript.

```powershell
$dir = Join-Path $env:LOCALAPPDATA 'Programs\VideoHaler'
$p = Start-Process -FilePath "$dir\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru
$p.ExitCode
Test-Path "$dir\VideoHaler.exe"
Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VideoHaler'
```

| Exitcode | Betekenis |
|---|---|
| 0 | Afgerond. Controleer bij verwijderen ook de twee genoemde locaties. |
| 1 of 2 | Afgebroken of NSIS-fout. |
| 5 | Schrijffout, bezet bestand of ongeschikte installatiemap. |
| 10 | De Windows-architectuur wordt niet ondersteund. |
| 11 | De proefmarkering of het geregistreerde pad klopt niet. |
| 32 | De app of een andere installatie houdt de mutex vast. Sluit normaal af en probeer opnieuw. |

De installatie verandert geen bestandsassociaties, PATH of automatische opstart. Stil verwijderen behoudt voorkeuren. Interactief kan `settings.json` ook worden gewist. Gecontroleerde engineversies blijven in het afzonderlijke profiel staan. Onbekende bestanden en opgeslagen media blijven behouden. De testoptie `/TESTDIR="..."` vereist een lege, expliciet gemarkeerde proefomgeving met `.videohaler-installtest`. Dit gebruikt uitsluitend `HKCU\Software\VideoHalerInstallerTest` en lokale submappen. Voer geen parallelle proeven uit. Voor A01 is een afzonderlijke schone Windows 11 x64-VM nodig met standaardaccount, netwerk uit en zonder ontwikkel- of mediatools. Installeer daar zonder testoptie, open de app, controleer de vier toolversies, herhaal A05 met uitsluitend loopback en test de gewone verwijderinterface.

## Versies, updatecontrole en vertrouwen

- Leg de nieuwe productversie vast in `Cargo.toml`. Werk `Cargo.lock` alleen na beoordeling bij. Vergelijk elke nieuwe vaste tool met de officiële hash en beschikbare handtekening. Leg downloadlocatie, platform, versie en archiefhash vast in `installer/toolchain.json` en de vier uitgepakte hashes in `installer/hashes.json`. Gebruik een nieuwe lege cache bij een versieovergang en controleer de uitpakpatronen in `scripts/get-tools.ps1`.
- De [officiële yt-dlp-sleutel](https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.12.12/public.key) heeft vingerafdruk `AC0C BBE6 848D 6A87 3464 AF4E 57CF 6593 3B5A 7581`. Vertrouw een sleutelwissel alleen na onafhankelijke bevestiging van de volledige vingerafdruk en een nieuwe gecontroleerde appbuild. Werk sleutelbestand, vaste controlewaarde in `src/update/verify.rs`, manifest en testmateriaal samen bij. Zie [sleutelbeheer](../assets/keys/README.md). De negatieve testsleutel in `tests/update` hoort uitsluitend bij de tests.
- De gecontroleerde basisversie blijft intact. Nieuwe versies komen in `%LOCALAPPDATA%\VideoHaler\engines\<versie>` met de ondertekende lijst en handtekening. Het actieve versiebestand heet `active.json`. Controleer de overgang vanuit de vorige build, de automatische terugval bij een beschadigde versie en **Vorige versie herstellen**. Een netwerkfout vereist geen herstel. `.\tests\update\test-updates.ps1 -Online` voert de aanvullende proef uit via GitHub.
- Werk Deno, FFmpeg en de app uitsluitend bij met een nieuwe setup. Gebruik de [door FFmpeg vermelde distributie](https://ffmpeg.org/download.html), controleer `-version` en `-buildconf` en wijs `--enable-nonfree` af. Actualiseer alle licentieteksten en bronarchieven bij gewijzigde versies.

## Optionele Authenticode-ondertekening

Gebruik uitsluitend een geautoriseerd certificaat in de persoonlijke Windows-certificaatopslag en [SignTool uit de Windows SDK](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool). De parameter is de openbare certificaatvingerafdruk. Er gaan geen privésleutels of wachtwoorden naar de repository of bouwopdracht.

```powershell
.\scripts\build-release.ps1 -Public -SigningThumbprint $env:VIDEOHALER_CERT -TimestampServer https://timestamp.digicert.com
```

De appkopie, via `!uninstfinalize` de verwijderaar en daarna de volledige setup krijgen SHA-256 en een RFC 3161-tijdstempel. De installatieproef vergelijkt de ondertekenaars. Zonder certificaat is de build ongetekend. SmartScreen kan een waarschuwing tonen. De definitieve controlesommen worden na deze stappen geschreven.

## Bronarchief en voorwaarden voor verspreiding

Voor de openbare versie voer je achtereenvolgens `.\scripts\build-release.ps1 -Public` en `.\scripts\source-rust.ps1` uit. Het tweede script verzamelt de Windows-afhankelijkheden uit Cargo.lock en de Rust-standaardbibliotheek. Lever dit aanvullende bronarchief met de eigen bronnen aan bij dezelfde release. Houd de externe yt-dlp-, Deno- en FFmpeg-programma’s buiten de openbare setup. Werk het acceptatieverslag en de verwijzingen naar de versie bij. Met `.\scripts\source-project.ps1` maak je vervolgens het kleine bronarchief met de documentatie en testbewijzen. Dat script voegt de controlesommen van het eigen bronarchief en het testverslag toe aan `dist/SHA256SUMS.txt`. Houd dit bestand naast de archieven. Controleer voor een nieuwe uitgave de selectie van proefbestanden, schermafbeeldingen en lokale paden.

De eigen code, het icoon en de eigen documentatie vallen onder [GPLv3](../LICENSE). De openbare uitgave bevat ook de licentie- en auteursrechtteksten van gebruikte bibliotheken. De [kennisgevingen](../THIRD_PARTY_NOTICES.md) beschrijven de externe componenten.

### Alleen voor de lokale bundel

Met `.\scripts\source-bundle.ps1` ontstaat `dist/VideoHaler-Bronnen-derden-1.1.0.zip`. Gebruik `-Offline` bij een gevulde `.cache/sources`. De [versielijst](../installer/sources.json) bevat SHA-256 en herkomst van de bewaarde archieven. Het script controleert de bytes na opname nogmaals. Dit archief gaat niet mee in de setup. Bouw het vooraf als de hash ook in `SHA256SUMS.txt` moet komen.

Het archief bevat de oorspronkelijke FFmpeg-bronrevisie, de vermelde externe bibliotheken uit Gyan's versieoverzicht, de release en bouwscripts van yt-dlp, EJS, CPython, de door yt-dlp gerapporteerde Python-bibliotheken en de Deno-bronboom. Er zijn geen wijzigingen aan deze componenten aangebracht. De namen en versies komen uit de werkelijke configuratie, de x264-encoderidentificatie en de tooluitvoer. De vastgelegde AMF-headers zijn een MSYS2-bronpakket met bijbehorende handtekening. Het archief wordt alleen opgeslagen en gehasht, niet uitgevoerd. Verifieer die handtekening met de toepasselijke MSYS2-sleutel voordat dit onderdeel voor een eigen herbouw wordt gebruikt.

**Voor verspreiding van een eigen offlinebundel met mediaprogramma’s.** De [GPL-voorwaarden van FFmpeg](https://github.com/FFmpeg/FFmpeg/blob/master/LICENSE.md) hangen af van de specifieke koppeling. De [Windows-binary van yt-dlp](https://github.com/yt-dlp/yt-dlp/blob/2026.12.12/README.md#licensing) bevat aanvullende GPL-code. De bundel is voorbereid voor licentiecontrole. De volledige overeenstemming met alle indirecte afhankelijkheden, distributiepatches, gebruikte PyInstaller-bootloader, MSYS2-bouwrecepten en third-partycomponenten van Deno/V8 is nog niet aangetoond. Vraag zo nodig eerst de exacte recepten en bijbehorende broncode bij de oorspronkelijke bouwers op. Controleer ook de voorwaarden voor statische MSVC-koppeling en codecs. Lever de volledige geverifieerde bijbehorende bronnen, wijzigingen, bouwinstructies, licenties en kennisgevingen bij een toegestane uitgifte samen met dezelfde versie van de binaries aan ontvangers. Deze aanvullende beoordeling is specifiek voor de variant waarin de externe programma’s zelf meegeleverd worden.
