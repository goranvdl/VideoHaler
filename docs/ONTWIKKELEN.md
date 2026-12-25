# Werken aan VideoHaler

[Overzicht](../README.md) · [Testprotocol](TESTEN.md) · [Bouwen en uitgeven](RELEASE.md)

VideoHaler is een Windows-app in Rust. Het venster en de wachtrij draaien in hetzelfde programma. Voor het ophalen, samenvoegen en controleren van media start de app aparte processen. Bij de openbare versie controleert [provision.rs](../src/provision.rs) de programma’s en plaatst ze na toestemming in `tools\` naast het programma. [first_run.rs](../src/first_run.rs) verzorgt de keuze tussen GitHub en een lokale map. De lokale bundel kan ze ook vooraf meeleveren.

## Van een lege map naar een werkende build

Gebruik Windows 11 x64 en PowerShell 7.4 of hoger. Installeer Git, rustup en de Visual Studio Build Tools met MSVC voor x64 en de Windows SDK. Controleer in een x64 Developer PowerShell of `cl.exe`, `link.exe` en `rc.exe` bereikbaar zijn.

```powershell
git clone https://github.com/goranvdl/VideoHaler.git
Set-Location VideoHaler
$pin = Get-Content .\installer\toolchain.json -Raw | ConvertFrom-Json
$env:RUSTUP_TOOLCHAIN = "$($pin.rust)-$($pin.target)"
rustup toolchain install $env:RUSTUP_TOOLCHAIN --profile minimal --component rustfmt --component clippy
.\scripts\build-release.ps1 -Public
```

De eerste bouw heeft internet nodig. Het script vult de downloadcache in `.cache\`, controleert de hulpmiddelen en maakt de setup in `dist\`. De geautomatiseerde installatieproef gebruikt een tijdelijke locatie. Sluit een actieve VideoHaler-instantie vóór je de proef start. Zie [releasebeheer](RELEASE.md) voor een offline herhaling.

**Het venster uitproberen zonder vaste installatie** kan met de volgende opdracht. Hiervoor is op de ontwikkelmachine ook Python 3 nodig als `python.exe`. De gewone gebruiker heeft geen losse Python-installatie nodig.

```powershell
.\scripts\gui-test.ps1 -Setup .\dist\VideoHaler-Setup-1.1.0-x64.exe
```

Kies in het eerste Engelse scherm **Nederlands** en daarna **Alle hulpmiddelen installeren** of **Lokale map kiezen…**. De map `.cache` uit een geslaagde build bevat de originele downloads voor de offlinekeuze. Kopieer de lokale testlink die het script afdrukt en plak die in de app. Wacht tot **Voltooid** verschijnt en open het bestand. Sluit daarna het venster. Het script controleert de testmedia, verwijdert de tijdelijke installatie en bewaart de proefbestanden. Zie [de vensterproef](TESTEN.md#proef-via-het-echte-venster) voor een test met 4K en losse audio.

## Snel testen tijdens ontwikkeling

Wil je de tests uitvoeren zonder de installer te maken? Bereid dezelfde Rust- en MSVC-omgeving voor en voer de volgende opdrachten uit. De eerste is nodig bij een nieuwe checkout of gewijzigde hulpmiddelen.

```powershell
.\scripts\get-tools.ps1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

[i18n.rs](../src/i18n.rs) bepaalt de actieve taal voor het venster en de werkers. Gebruik `tr("English", "Nederlands")` voor vaste teksten. De optionele sleutel `language` in settings.json gebruikt `en` of `nl`. Een ontbrekende of onbekende taal geeft Engels. De verwijderwizard leest deze sleutel uit de eerste regels van het opgeslagen bestand. Test bij wijzigingen aan de instellingen ook de taal van deze wizard.

De tests zoeken de hulpmiddelen in de projectmap. De app zoekt `tools\` naast `VideoHaler.exe`. Daarom kan een losse `cargo run` wel een venster opleveren maar bij de eerste download hulpmiddelen missen. Gebruik voor een volledige bedieningstest de geïnstalleerde proefversie.

## Wat er na het plakken gebeurt

| Stap | Waar je begint | Gedrag |
| --- | --- | --- |
| 1. Invoer | [main.rs](../src/main.rs) en [input.rs](../src/input.rs) | Het venster verwerkt toetsen en plakacties. De parser valideert iedere HTTP(S)-link en behoudt de oorspronkelijke query. Bij meerdere regels volgt één bevestiging. |
| 2. Inplannen | [queue.rs](../src/queue.rs) en [settings.rs](../src/settings.rs) | Een taak krijgt een eigen kopie van bestemming en formaat. Elke poging krijgt een eigen nummer. Een worker meldt voortgang via een kanaal aan het venster. |
| 3. Bron lezen | [engine.rs](../src/engine.rs) en [adapter.rs](../src/engine/adapter.rs) | yt-dlp levert metadata en de beschikbare sporen. De adapter verwerkt de gestructureerde uitvoer. Deno is beschikbaar voor JavaScript-verwerking. |
| 4. Formaat kiezen | [selection.rs](../src/engine/selection.rs) | De selectie houdt rekening met de korte beeldzijde en compatibiliteit. Als de gebruiker moet kiezen, kan de wachtrij een andere taak oppakken. |
| 5. Verwerken | [media.rs](../src/engine/media.rs) en [process.rs](../src/process.rs) | FFmpeg verwerkt de gekozen sporen en FFprobe controleert het resultaat. Een Windows Job Object koppelt de procesboom aan de taak voor annulering. |
| 6. Opslaan | [storage.rs](../src/storage.rs) en [rows.rs](../src/rows.rs) | De app controleert het pad en voorkomt overschrijven bij gelijke namen. Mislukt alleen de laatste verplaatsing, dan blijft het gecontroleerde bestand beschikbaar voor een andere bestemming. |

[maintenance.rs](../src/maintenance.rs) en [update.rs](../src/update.rs) regelen updates van yt-dlp. De controle kan tijdens downloads plaatsvinden. Activeren of terugzetten wacht op een vrije wachtrij. De [notities over sleutelbeheer](../assets/keys/README.md) beschrijven de verificatie en aparte online proeven.

## Een wijziging controleren

- **Invoer of venster** — Voer `cargo test --locked --bin VideoHaler` uit en bekijk de wijziging in de vensterproef. Controleer ook een klein venster en beide thema's.
- **Mediaverwerking** — Gebruik `cargo test --locked --test engine`. De lokale server levert zelfgemaakte testpatronen, audiotonen en afzonderlijke beeld- en geluidssporen.
- **Procesbeheer** — Gebruik `cargo test --locked --test process` voor annuleren, time-outs en foutieve uitvoer.
- **Installatie** — Herhaal de volledige bouw en controleer `dist/BUILD.md`. Het [acceptatieverslag](../dist/TESTVERSLAG.md) onderscheidt de proeven van 1.1.0 en de oorspronkelijke offlinebundel. Een nieuwe build werkt dat verslag niet automatisch bij.

De bouw schrijft ook versies, controlesommen en een licentie-inventaris. Controleer met `git status --short` en `git diff` welke bestanden bij je wijziging horen. Laat persoonlijke instellingen, aanmeldgegevens, tijdelijke bestanden en lokale downloads buiten commits.
