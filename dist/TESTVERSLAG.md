# VideoHaler 1.0.0 voor Windows x64 – acceptatie

**25 december 2026 · persoonlijke, ongetekende testbuild.** De installatie, het plakken van een lokale link, het opslaan en het afspelen van het bestand zijn op deze Windows-pc daadwerkelijk uitgevoerd.

| Artefact | Waarde |
|---|---|
| Offline setup | [VideoHaler-Setup-1.0.0-x64.exe](https://github.com/goranvdl/VideoHaler/releases/download/v1.0.0/VideoHaler-Setup-1.0.0-x64.exe) |
| Grootte | 153.160.840 bytes |
| SHA-256 | `8b2c08828b57d6018345d19169a9fb3cf7183ea049c488c3214d8de1840a2b5d` |
| Authenticode | Niet ondertekend. Geen geautoriseerde ondertekeningsidentiteit gebruikt. |
| Bewijs | [Bouw- en installatielog](BUILD.md) · [versies en DLL-importen](versions.json) · [controlesommen](https://github.com/goranvdl/VideoHaler/releases/download/v1.0.0/SHA256SUMS.txt) · [testinstructies](../docs/TESTEN.md) |

## Omgeving en afbakening

- **Windows** betreft de werkelijke Windows 11 x64-bouwmachine, build 26300, PowerShell 7.6.9. De geïnstalleerde GUI liep met alleen System32 in PATH en tijdelijke lokale appgegevens, downloadmap, programma- en snelkoppelingsmappen. De proef gebruikte de aparte HKCU-sleutel van de installer. De persoonlijke Downloads-map is niet voor tests gebruikt.
- **Programma** gebruikt Rust 1.101.0, x86_64-pc-windows-msvc, eframe/egui 0.33.3, NSIS 3.13 Unicode, yt-dlp 2026.12.12, Deno 2.9.10, yt-dlp-ejs 0.9.0, FFmpeg en FFprobe 9.1 essentials. De testserver draait alleen tijdens de proeven en luistert uitsluitend op loopback.
- **Automatisch** omvat Rust-tests op Windows, echte mediaprocessen en apart vermelde testdubbels. De releaseopdracht slaagde ook met de lokale offline cache. De eindsuite telde 33 geslaagde tests, geen mislukkingen en twee bewust apart gehouden updatetests. Ook die twee zijn afzonderlijk uitgevoerd en geslaagd. Het testlog van een nieuwe build vervangt het bestaande BUILD.md.
- **Venster** betreft bediening van de uit de setup geïnstalleerde app met Windows-invoer en schermafbeeldingen. Verschillende proeven volgden elkaar op met proefbuilds van dezelfde productversie. Na visuele controle zijn de titeluitlijning, het vinkje en de hoogte van Instellingen na meerdere links verbeterd. De laatste wijziging heeft een eigen regressietest voor zowel zichtbaarheid als onderlinge positie van bedieningselementen. Ook de kleinste afmeting van het geoptimaliseerde programma is in Windows beproefd.
- **Niet aangetoond** zijn de schone offline VM, schermen met fysiek veranderde DPI en een toegestane YouTube-, Vimeo- of TikTok-proef. De testomgeving had netwerktoegang. Alleen de releaseopdracht met de offline optie draaien bewijst geen netwerkisolatie van de pc.

## Acceptatiematrix

Waar een eis meerdere zelfstandige proeven bevat, staan de niet uitgevoerde delen op een eigen regel.

| ID | Omgeving en uitvoering | Verwacht | Waargenomen | Status |
|---|---|---|---|---|
| A01 | Schone Windows 11-VM zonder ontwikkeltools, netwerk los | Installeren als standaardgebruiker en starten met alle tools | Hier was geen ingerichte VM of Windows Sandbox beschikbaar. De geïsoleerde proef op de bouwmachine staat onder A05 en A17. | Niet uitgevoerd |
| A02 | Venster en egui-gebeurtenistest | Eén taak per invoeractie | Startfocus op het URL-veld. Plakken, Enter, plakknop en expliciet plakken via rechtsklik leverden afzonderlijke taken. Met autostart uit vulde Ctrl+V alleen het veld. Dubbele plakevents en plakken in Instellingen startten geen extra taak. | Geslaagd |
| A03 | Venster, invoer- en adaptertests | Afwijzing, aantallen, behoud van query | Bij een actieve kopie bleef één rij staan. Vier ingevoerde regels gaven twee geldige, één dubbele en één ongeldige regel. Lege tekst, onveilige schema's, credentials en een te lange link zijn apart verwerkt. Het argument met ampersand, procentcodering en fragment bleef gelijk. | Geslaagd |
| A04 | Engine op loopback en metadatafixtures | Alleen losse video, geen verzameling of livebron | Link met lijstparameter leverde één video. De RSS-lijst werd zonder ophalen van de items geweigerd. Live-DASH, kanaal, profiel, toekomstige uitzending en een lijst met één item zijn afgewezen. De kanaal- en profielgevallen gebruikten testdata. | Geslaagd |
| A05 | Geïnstalleerd venster, System32 op PATH, lokale server | Afspeelbare MP4 in de gekozen map | [clip.mp4](proef/clip.mp4), 469.363 bytes, 640 × 360 H.264 en AAC. Volledig gedecodeerd met de meegeleverde FFmpeg. **Bestand openen** startte VLC en [het patroon was zichtbaar](screenshots/07-afspelen.jpg). | Geslaagd |
| A06 | Venster en echte DASH-integratietest | Hoogste aangeboden resolutie met geluid | [test.mp4](proef/test.mp4), 40.707 bytes, 3840 × 2160 HEVC plus AAC uit een los spoor. FFprobe gaf beide sporen, FFmpeg decodeerde het resultaat. Bij 1080p werd de H.264-variant van 1920 × 1080 gekozen. | Geslaagd |
| A07 | Selectietests en loopback | Echte maxima, geen opschaling, expliciete keuze | 720, 1080, 1440 en 2160 op de korte zijde, plus 8K in de selectieproef. Werkelijke verticale clip bleef 720 × 1280. Bij FFV1 volgde MKV na keuze zonder nieuwe media-aanvraag. De lagere MP4-optie is op metadata getest. | Geslaagd |
| A08 | Venster en lokale mediatests | M4A, MP3 en origineel zonder video, duidelijke stilte | [M4A](proef/test.m4a) bevat alleen AAC. De AAC-pakketten bleven gelijk voor M4A en origineel. MP3 leverde één MP3-spoor. Stille bron kreeg een melding en werd geweigerd in audiomodus. | Geslaagd |
| A09 | Venster, server zonder lengte en testproces | Voortgang per fase, pas na controle klaar | Neutraal pictogram, duur na inspectie, ontvangen bytes zonder verzonnen totaal. Bij bekende grootte o.a. 46%, 217,8 van 469,4 kB, 52,4 kB/s en nog 4 sec. Op beeld volgde losse audio. Geen voltooiing bij hangende nabewerking. | Geslaagd |
| A10 | Productiewachtrij met tien HTTP-taken | Maximaal twee actieve werkers, fouten blokkeren niet | Piek twee. Acht succesvolle taken, één 403 en één annulering in de eerste ronde. Na twee nieuwe pogingen stonden tien unieke bestanden en geen tijdelijke mappen in het testdoel. | Geslaagd |
| A11 | Windows Job Objects, testproces, echte overdracht en venster | Annuleren zonder achterblijvende kinderen of vals succes | Tijdens metadata, overdracht en samenvoegen zijn ouder en kind beëindigd. Een onafhankelijk proces bleef werken. Afsluiten met een lopende taak gaf beide opties. Na stoppen bleven uitsluitend de drie voltooide testbestanden over. | Geslaagd |
| A12 | Windows-bestandstests, instellingsherstel en proefprofiel | Veilige namen, Unicode, behoud bij botsing | Spaties, Zoë, emoji, apparaatnamen en lange titels zijn beproefd. Twee gelijktijdige plaatsingen behielden beide bestanden. De GUI produceerde ook test.m4a en test (2).m4a. Een afwijkend pad bleef behouden na opnieuw inlezen. | Geslaagd |
| A13 | Loopback, lokale padproef en foutinjectie | 403, 429, time-out, ruimte en rechten geven een bruikbare fout | HTTP 403 en 429, ontbrekende map, onmogelijk ruimteverzoek en echt vastlopend testproces beproefd. Volle schijf en geweigerde schrijfrechten zijn als procesfouten ingebracht. De echte schijf is niet gevuld. Plaatsing in een andere map behield de inhoud. | Geslaagd |
| A14 | Windows-testproces en loopback | Geen onveilig bestand of succes na procesfout | Kapotte JSON, leeg of ongeldig bestand, uitvoerbare inhoud, ontsnapt pad en fout na 100% zijn afgewezen. Het controlebestand elders bleef intact. | Geslaagd |
| A15 | Offline testdata, aparte testsleutel, twee officiële uitvoerbare bestanden en GitHub | Alleen geldige update activeren, herstel na beschadiging | De productiecode activeerde 2026.12.12 na 2026.12.06 en herstelde 2026.12.06. Een verkeerd ondertekende lijst, gewijzigde bytes, verwisseld pakket en onderbroken wissel zijn beproefd. Beschadiging activeerde herstel. De oudere basis voor de versievergelijking is gesimuleerd. | Geslaagd |
| A16 | Tijdelijk profiel, parser en diagnoseproeven | Uit betekent geen automatische controle, veilig herstel zonder tokens | Onderhoud toonde geen eerdere controle bij uitgeschakelde updates. Er stond geen actieve updateadministratie in het verse profiel. Pas na **Nu controleren** verscheen de melding dat geen nieuwere engine beschikbaar was. Beschadigde JSON herstelde met een melding. Testtokens stonden niet in instellingen of foutmeldingen. Geen pakketopname van het netwerk gemaakt. | Geslaagd |
| A17 | NSIS in tijdelijke Windows-testmap en eigen HKCU-sleutel | Stille installatie, upgrade en reparatie met behoud van gegevens | Proefpakket 0.9.9 met dezelfde app, vervolgens 1.0.0. Bezet gaf 32, bestandsvergrendeling 5 met herstel. Ontbrekende FFprobe kwam terug. Eén Start-snelkoppeling en één registratie na herinstallatie. | Geslaagd |
| A18 | Stille verwijdering, wachten op volledige procesboom | Alleen bekende bestanden weg | Programmabestanden, testregistratie en Start-snelkoppeling weg. De SHA-256 van voorkeuren, eigen video en onbekend tekstbestand bleef identiek. Zie BUILD.md. | Geslaagd |
| A18 | Interactieve verwijderwizard | Verwijderen met behoud van voorkeuren en media | De wizard toonde de gemarkeerde proefmap. **Ook mijn voorkeuren wissen** stond uit en is uit gelaten. De registratie en snelkoppeling verdwenen. Alle zes gecontroleerde bestanden bleven identiek. | Geslaagd |
| A19 | Echt venster en geautomatiseerde egui-rendering | Thema's, toetsenbord, klein venster, honderd taken | Licht en donker, toetsenbordfocus, Ctrl+V en Enter in Windows gecontroleerd. Honderd rijen met uiteenlopende statussen zijn getekend bij 480 × 360 en 780 × 540 op 100%, 150% en 200%. Geen consolevenster waargenomen tijdens downloads. | Geslaagd |
| A19 | Fysieke monitorwissel en gewijzigde Windows-schaal | Leesbaarheid bij echte monitorwissel | De DPI-simulatie vervangt geen fysieke monitorproef. | Niet uitgevoerd |
| A20 | Wikimedia Commons via de geïnstalleerde app, yt-dlp 2026.12.12 | Externe individuele bron herkennen en ophalen | De extractor Wikimedia leverde 960 × 540 VP9, 39.426 bytes, MP4 zonder audio. FFprobe en volledige decodering geslaagd. Het venster meldde dat de bron geen geluid heeft. | Geslaagd |
| A20 | YouTube, Vimeo en TikTok | Toegestane externe video per bron | Er was geen expliciet toegestane testlink voor deze diensten beschikbaar. Hun extractors zijn aanwezig. Dit bewijst geen geslaagde download. | Niet uitgevoerd |

## Bewijs en herkomst

Drie schermafbeeldingen met een lokaal Windows-profielpad blijven buiten de repository en het bronarchief. De nummering van de andere afbeeldingen is behouden.

[Leeg venster](screenshots/01-leeg.jpg) · [Overdracht](screenshots/02-download.jpg) · [Voltooid](screenshots/03-voltooid.jpg) · [4K en Wikimedia](screenshots/05-4K.jpg) · [Dubbele invoer](screenshots/06-dubbel.jpg) · [Afspelen](screenshots/07-afspelen.jpg) · [Meerdere links](screenshots/08-links.jpg) · [Afsluitvraag](screenshots/09-afsluiten.jpg) · [Parallelle taken](screenshots/10-parallel.jpg)

Extra schermproef met de geoptimaliseerde executable op de bouwmachine, zonder installatie en met een tijdelijk profiel. [480 × 360](screenshots/11-klein.jpg) · [Onderhoud](screenshots/12-onderhoud.jpg)

De drie bestanden in **proef** bevatten zelf gegenereerde testpatronen en een synthetische testtoon. De externe platformproef gebruikte [Bounce-ball.webm van Thecd3m](https://commons.wikimedia.org/wiki/File:Bounce-ball.webm), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), volgens de [hergebruikinformatie van Wikimedia Commons](https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia). Het videobitspoor is in een MP4-container geplaatst. Dit externe bestand is geen onderdeel van de distributie.

## Eindcontrole met het geleverde installatiebestand

De laatste installatie uit **dist** heeft de lokale H.264-clip, de 4K-DASH-video, de Wikimedia-video en de afzonderlijke M4A geproduceerd. Alle vier zijn volledig gedecodeerd met de meegeleverde hulpmiddelen. Na de dialoog met meerdere links zijn de bedieningselementen van Instellingen in het echte venster gecontroleerd. De knoppen en tabbladen bleven gescheiden en leesbaar. [Onderhoud vóór controle](screenshots/14-onderhoud.jpg) · [Na expliciete controle](screenshots/15-controle.jpg) · [Audio-export](screenshots/16-audio.jpg)

Bij de zichtbare verwijderwizard zijn de [standaardkeuzes](screenshots/18-behoud.jpg) gebruikt. De [wizard meldde voltooiing](screenshots/19-verwijderd.jpg). Het testscript heeft gewacht tot de procesboom afgesloten was en de registratie, snelkoppeling en programmabinary gecontroleerd. De tabel geeft de SHA-256 die vóór en na het verwijderen gelijk was.

| Bestand in de proefomgeving | SHA-256 vóór en na |
|---|---|
| bewaren.txt | `774bde9e19109d942fb601231c778c050c7d61aa73efe27c287911af998b87b5` |
| settings.json | `553a4645a973eab113d0265dd6671751af5df89f0c6cdc799771677ddd0b54b8` |
| clip.mp4 | `93bd623b052ea80b0b2da8620af108c5ff701e2e6ee83075094b3bfeb28cab2e` |
| test.mp4 | `7198257d0132a7aad383c3a0b22bbd49273a7fc66706ef1d8ced206854fb12c6` |
| test.m4a | `3aa4c4c17d77d749f2ba78737cd1175d5300e8bfbbe9400c78485fe980f640c6` |
| Bounce-ball.mp4 | `8c17dd95c2d5a9a91e008137860e2191fc76050a22d345c5bb357ace9905bb1d` |

## Resterende vrijgavecontroles

Deze testbuild is bedoeld voor persoonlijk gebruik. De GitHub-repository en de [uitgave](https://github.com/goranvdl/VideoHaler/releases/tag/v1.0.0) zijn privé. De [licentienotities](../THIRD_PARTY_NOTICES.md) en het [bronarchief van derden](https://github.com/goranvdl/VideoHaler/releases/download/v1.0.0/VideoHaler-Bronnen-derden-1.0.0.zip) zijn beschikbaar. Voor verspreiding moeten onder andere de volledige bijbehorende bronnen van indirecte afhankelijkheden, de exacte bouwrecepten, de PyInstaller-bootloader en de runtime- en codecvoorwaarden nog worden gecontroleerd. Zie [releasebeheer](../docs/RELEASE.md).
