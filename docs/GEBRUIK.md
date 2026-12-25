# VideoHaler gebruiken op Windows 11

**Kopieer een videolink, open VideoHaler en druk op Ctrl+V.** Met de standaardinstellingen komt de video in je Windows-map **Downloads**. Wil je alleen het geluid bewaren, kies dan vóór het plakken **Alleen audio**.

[Installeren](#installeren) · [Eerste video](#je-eerste-video-opslaan) · [Audio](#alleen-audio-opslaan) · [Wachtrij](#meerdere-links-en-de-wachtrij) · [Problemen](#problemen-oplossen) · [Privacy](#privacy-en-verwijderen)

## Installeren

1. Volg de [instructies in de README](../README.md) om het installatiebestand uit de privérelease op GitHub te downloaden of zelf te bouwen. Kies voor Windows 11 x64 het bestand `VideoHaler-Setup-<versie>-x64.exe`.
2. Controleer bij een download of de SHA-256 overeenkomt met de controlesom van diezelfde release. De testversie 1.0.0 is niet ondertekend. Windows kan daarom een onbekende uitgever melden. Bij een afwijkende controlesom of twijfel over de herkomst open je het bestand niet.
3. Dubbelklik op het installatiebestand. Vink desgewenst **Snelkoppeling op het bureaublad** aan. Laat in het laatste scherm **VideoHaler starten** aangevinkt. Later vind je de app in het menu **Start**.

De installatie geldt voor je eigen Windows-account en werkt offline. Alle hulpmiddelen zitten in de setup. Voor een video op internet heb je uiteraard een verbinding nodig.

## Je eerste video opslaan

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
| Een hulpprogramma ontbreekt of is beschadigd | Sluit VideoHaler en voer de vertrouwde setup opnieuw uit. |

Bij een mislukte taak kun je via **Details → Details kopiëren** de foutmelding en de fase bewaren. Doe dit vóór je de app sluit. De versie van VideoHaler vind je onder **Instellingen → Onderhoud → Over VideoHaler**.

## Updates en weergave

Via **Instellingen → Onderhoud** zie je de versie van yt-dlp, het onderdeel dat websites en media herkent. Standaard controleert VideoHaler tijdens gebruik hoogstens eens per 24 uur op updates via GitHub. Een geverifieerde versie wordt actief zodra er geen actieve taken meer zijn. Rond ook openstaande keuzes af. Zet **Automatisch bijwerken via GitHub** uit om uitsluitend zelf te controleren.

Voor een nieuwe versie van VideoHaler zelf, FFmpeg of Deno gebruik je een nieuwe setup. Via **Instellingen → Weergave** kies je **Windows volgen**, **Licht** of **Donker**.

## Privacy en verwijderen

Gebruik alleen materiaal waarvoor je toestemming hebt en waarvan de voorwaarden downloaden toestaan. VideoHaler kan dit niet voor je vaststellen. Het importeert geen browsercookies en omzeilt geen aanmelding, betaalmuur, regiobeperking of kopieerbeveiliging. Websiteondersteuning kan veranderen. Het [testverslag](../dist/TESTVERSLAG.md) vermeldt welke bronnen werkelijk zijn geprobeerd.

De website en de servers voor media en miniaturen ontvangen je aanvragen. VideoHaler leest het klembord bij een plakactie en bewaart geen downloadgeschiedenis. Na afsluiten is de wachtrij leeg. Windows en je mediaspeler kunnen zelf recente bestanden bijhouden.

Verwijder de app via **Windows-instellingen → Apps → Geïnstalleerde apps → VideoHaler → Verwijderen**. Je mediabestanden blijven staan. Je voorkeuren blijven standaard bewaard in `%LOCALAPPDATA%\VideoHaler\settings.json`. Kies **Ook mijn voorkeuren wissen** om dit bestand te verwijderen. Eerder opgehaalde versies van yt-dlp kunnen in de submap `engines` blijven staan.
