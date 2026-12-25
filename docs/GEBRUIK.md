# VideoHaler gebruiken op Windows 11

**Kopieer een videolink, open VideoHaler en druk op Ctrl+V.** Met de standaardinstellingen komt de video in je Windows-map **Downloads**. Wil je alleen het geluid bewaren, kies dan vóór het plakken **Alleen audio**.

[Installeren](#installeren) · [Eerste video](#je-eerste-video-opslaan) · [Audio](#alleen-audio-opslaan) · [Wachtrij](#meerdere-links-en-de-wachtrij) · [Problemen](#problemen-oplossen) · [Privacy](#privacy-en-verwijderen)

## Installeren

1. Download [VideoHaler-Setup-1.1.0-x64.exe](https://github.com/goranvdl/VideoHaler/releases/download/v1.1.0/VideoHaler-Setup-1.1.0-x64.exe) voor Windows 11 x64. Houd voor de eerste installatie minstens 600 MB ruimte vrij.
2. Controleer de SHA-256 met de [instructies in de README](../README.md#aan-de-slag) en de controlesom uit dezelfde bouw. De testversie 1.1.0 is niet ondertekend. Windows kan daarom een onbekende uitgever melden. Bij een afwijkende controlesom of twijfel over de herkomst open je het bestand niet.
3. Dubbelklik op het installatiebestand. Vink desgewenst **Create a desktop shortcut** aan. Laat in het laatste scherm **Launch VideoHaler** aangevinkt. Later vind je de app in het menu **Start**.
4. De setup en de app beginnen in het Engels. Klik naast **Language** op **Nederlands**. De keuze wordt meteen actief en blijft bij de volgende start bewaard.
5. Kies **Alle hulpmiddelen installeren** (Engels **Install all tools**). VideoHaler downloadt de vier programma’s eenmalig via GitHub (circa 187 MB). De app controleert de bestanden en opent daarna het invoerveld. Heb je al de juiste programma’s in een bestaande installatie, dan kan deze stap worden overgeslagen.

![Eerste start met Nederlands geselecteerd en één knop voor de vier hulpmiddelen](../dist/screenshots/21-start-nl.jpg)

## Taal wijzigen

Open **Settings → Appearance → Nederlands**. Je hoeft VideoHaler niet opnieuw te starten. Terugschakelen kan via **Instellingen → Weergave → English**. Bij een upgrade met al geïnstalleerde hulpmiddelen vind je de taalkeuze ook hier. Meldingen die al binnenkwamen, kunnen in de vorige taal blijven staan. Windows bepaalt zelf de taal van de systeemvensters.

![Taal wijzigen onder Settings en Appearance](../dist/screenshots/23-language.jpg)

## Hulpmiddelen offline installeren

De Windows-setup zelf werkt zonder netwerk. Om VideoHaler ook offline klaar te maken, download je op een andere pc de volgende vijf bestanden rechtstreeks bij de aanbieders. Bewaar ze samen in één map op bijvoorbeeld een USB-stick. Behoud de exacte namen, ook van de twee bestanden met controlesommen. Laat beide zipbestanden ingepakt.

- [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe)
- [SHA2-256SUMS](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/SHA2-256SUMS)
- [SHA2-256SUMS.sig](https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/SHA2-256SUMS.sig)
- [deno-x86_64-pc-windows-msvc.zip](https://github.com/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip)
- [ffmpeg-9.1-essentials_build.zip](https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip)

Klik bij de eerste start van VideoHaler op **Lokale map kiezen…** en wijs die map aan. Bij een afwijkende controlesom weigert de app de bestanden. Download in dat geval het betreffende bestand opnieuw van de bovenstaande locatie. Schakel **yt-dlp automatisch bijwerken via GitHub** uit als je ook later geen automatische updatecontrole wilt.

## Je eerste video opslaan

De voorbeelden hieronder tonen de Nederlandse interface. Sommige beelden zijn gemaakt met versie 1.0.0.

1. Open in je browser één video die je mag downloaden. Kopieer de volledige link uit de adresbalk of via de deelknop van de website.
2. Kijk in VideoHaler onder het invoerveld of **Video** is geselecteerd. Klik op de mapnaam om de bestemming in Verkenner te openen.
3. Druk op **Ctrl+V** of klik bij een leeg veld op **Plakken en downloaden**. Typ je de link zelf, druk dan op **Enter** of klik op **Downloaden**.
4. Wacht tot de taak **Voltooid** meldt. Klik op **Bestand openen** om af te spelen of op **In Verkenner tonen** om het bestand te selecteren.

![Een voltooide testvideo met de knoppen Bestand openen en In Verkenner tonen](../dist/screenshots/03-voltooid.jpg)

Wil je de link eerst nalezen? Zet onder **Instellingen → Downloads** de optie **Automatisch starten bij plakken** uit. **Ctrl+V** en **Plakken** in het rechtermuismenu vullen dan alleen het veld. **Plakken en downloaden** blijft direct starten. Via het rechtermuismenu kun je ook het veld **Wissen**.

## Alleen audio opslaan

Klik onder het invoerveld op **Alleen audio** en plak de link. Standaard krijg je een M4A-bestand. Voor een ander formaat open je **Instellingen → Downloads**, selecteer je **Alleen audio** en kies je een van de volgende opties.

| Keuze | Wat je krijgt |
| --- | --- |
| **M4A** | AAC-geluid. Een bestaande AAC-track blijft behouden. |
| **MP3** | Een MP3-bestand voor bijvoorbeeld een oudere speler. Omzetten verbetert de oorspronkelijke geluidskwaliteit niet. |
| **Originele audio** | Het originele geluid zonder hercodering. De bestandsextensie hangt af van de bron. |

Klik op **Gereed** en plak de link. Kies op het hoofdscherm weer **Video** voor je volgende film. Een stille video kun je wel als video bewaren. Er is dan geen audiotrack om op te slaan.

![De stand Alleen audio met een opgeslagen M4A-bestand en een eerder gedownloade stille video](../dist/screenshots/16-audio.jpg)

## Map en beeldkwaliteit kiezen

- **Andere bestemming** — Ga naar **Instellingen → Downloads → Map kiezen…** en selecteer een map waarin je bestanden kunt opslaan. Controleer je keuze met **Map openen**.
- **Hoogste resolutie** — Kies onder **Video → Kwaliteit** voor **Beste kwaliteit**. Ook 4K en hoger komen in aanmerking als de bron die aanbiedt.
- **Resolutie begrenzen** — Kies een maximum van 2160p, 1440p, 1080p of 720p. De kortste beeldzijde telt. Een staande video van 720 × 1280 past dus binnen 720p. Een kleinere video blijft op zijn oorspronkelijke resolutie.

De map, het formaat en de kwaliteit liggen per taak vast zodra je de link toevoegt. Wil je een bestaande taak met andere instellingen starten, annuleer hem dan en plak de link opnieuw.

## Meerdere links en de wachtrij

Plak één volledige link per regel, zonder begeleidende tekst. Controleer de aantallen in **Meerdere links**. Klik op **Geldige links toevoegen** of op **Annuleren**. Een geldige link heeft de juiste vorm. Pas bij het ophalen blijkt of de video beschikbaar is.

![Het bevestigingsvenster telt twee geldige links, één dubbele en één ongeldige regel](../dist/screenshots/08-links.jpg)

VideoHaler start de taken in volgorde van toevoegen. Standaard lopen er twee tegelijk. Onder **Instellingen → Downloads → Gelijktijdige taken** kies je één tot vier.

| Wat je ziet | Wat je kunt doen |
| --- | --- |
| **Deze video staat al in de wachtrij** | De bestaande taak licht kort op. Dezelfde link kun je wel apart als audio toevoegen. |
| Een draaiende indicator en een aantal ontvangen bytes | De totale grootte is nog onbekend. Laat de taak doorlopen. |
| **100%** gevolgd door een nieuwe fase | Eén spoor is binnen. Daarna kunnen nog audio, samenvoegen en bestandscontrole volgen. |
| **Keuze nodig** met formaten | Lees de resolutie bij elke knop. MKV kan de hoogste kwaliteit behouden. Een beschikbare MP4-versie kan kleiner zijn. Een optie boven je ingestelde grens vraagt ook om bevestiging. Andere taken gaan intussen door. |
| **Geannuleerd** of **Mislukt** | Klik op **Opnieuw proberen** voor een nieuwe poging met dezelfde instellingen. |

**Uit lijst** en **Voltooide taken wissen** laten je bestanden staan. Bestaat een naam al, dan krijgt het nieuwe bestand een volgnummer, bijvoorbeeld `Vakantie (2).mp4`.

Wil je verder downloaden terwijl je iets anders doet, minimaliseer het venster. Bij afsluiten met actieve taken kun je **Doorgaan met downloaden** kiezen. Met **Taken stoppen en afsluiten** gaan onvoltooide downloads verloren.

## Problemen oplossen

| Probleem | Aanpak |
| --- | --- |
| Geen tekst op het klembord of een ongeldige link | Kopieer alleen het volledige webadres. Gebruik een HTTP- of HTTPS-link zonder spaties of inloggegevens. Sluit eerst het venster **Instellingen**. |
| Afspeellijst, kanaal of live-uitzending | Open de afzonderlijke video en kopieer die link. Wacht bij een livestream tot de opname beschikbaar is. |
| Toegang geweigerd of te veel aanvragen | Controleer bij fout 403 of de link nog geldig en openbaar is. Wacht bij fout 429 en verlaag het aantal gelijktijdige taken. |
| Schijf vol of map onbereikbaar | Maak ook ruimte voor tijdelijke beeld- en geluidssporen. Sluit een externe schijf opnieuw aan. Bij **Mislukt** kun je via **Andere map** opnieuw beginnen. |
| **Keuze nodig** met **Andere map kiezen** | Laat de app open. Het bestand is al gecontroleerd. Kies in deze taak een schrijfbare map om het zonder nieuwe download te bewaren. |
| MP4 speelt niet af | Probeer via **In Verkenner tonen → Openen met** een speler die de gebruikte videocodec ondersteunt. MP4 kan onder meer H.264, HEVC of AV1 bevatten. |
| Een website werkt sinds kort niet meer | Open **Instellingen → Onderhoud** en klik op **Nu controleren**. Werkt de site juist sinds een update niet meer, probeer dan **Vorige versie herstellen** als die knop beschikbaar is. |
| Een hulpprogramma ontbreekt of is beschadigd | Wacht tot de wachtrij klaar is. Kies **Instellingen → Onderhoud → Hulpmiddelen herstellen…** en kies opnieuw voor ophalen of de lokale map. Bij ontbrekende bestanden verschijnt dit scherm ook na een herstart. |

Bij een mislukte taak kun je via **Details → Details kopiëren** de foutmelding en de fase bewaren. Doe dit vóór je de app sluit. De versie van VideoHaler vind je onder **Instellingen → Onderhoud → Over VideoHaler**.

## Updates en weergave

Via **Instellingen → Onderhoud** zie je de versie van yt-dlp, het onderdeel dat websites en media herkent. Standaard controleert VideoHaler tijdens gebruik hoogstens eens per 24 uur op updates via GitHub. Een geverifieerde versie wordt actief zodra er geen actieve taken meer zijn. Rond ook openstaande keuzes af. Zet **Automatisch bijwerken via GitHub** uit om uitsluitend zelf te controleren.

Gebruik voor een nieuwe VideoHaler-versie de nieuwe setup. Als de vastgelegde versie van FFmpeg of Deno is gewijzigd, kies je na de upgrade **Hulpmiddelen herstellen…**. Via **Instellingen → Weergave** kies je **Windows volgen**, **Licht** of **Donker**.

## Privacy en verwijderen

Gebruik alleen materiaal waarvoor je toestemming hebt en waarvan de voorwaarden downloaden toestaan. VideoHaler kan dit niet voor je vaststellen. Het importeert geen browsercookies en omzeilt geen aanmelding, betaalmuur, regiobeperking of kopieerbeveiliging. Websiteondersteuning kan veranderen. Het [testverslag](../dist/TESTVERSLAG.md) vermeldt welke bronnen werkelijk zijn geprobeerd.

De website en de servers voor media en miniaturen ontvangen je aanvragen. VideoHaler leest het klembord bij een plakactie en bewaart geen downloadgeschiedenis. Na afsluiten is de wachtrij leeg. Windows en je mediaspeler kunnen zelf recente bestanden bijhouden.

Verwijder de app via **Windows-instellingen → Apps → Geïnstalleerde apps → VideoHaler → Verwijderen**. Je mediabestanden blijven staan. Je voorkeuren blijven standaard bewaard in `%LOCALAPPDATA%\VideoHaler\settings.json`. Kies **Ook mijn voorkeuren wissen** om dit bestand te verwijderen. Eerder opgehaalde versies van yt-dlp kunnen in de submap `engines` blijven staan.
