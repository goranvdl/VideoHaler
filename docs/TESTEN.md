# Testprotocol voor Windows

De afgevinkte waarnemingen staan in [TESTVERSLAG.md](../dist/TESTVERSLAG.md). Dit document beschrijft de herhaalbare proeven. Gebruik de setup uit de huidige build. Gebruik een tijdelijk profiel en bewaar nooit productiegegevens in een proefmap.

## Geautomatiseerde proeven

Zorg bij een verse Git-clone dat je eerst stap 1 uitvoert of de hulpmiddelen ophaalt met `.\scripts\get-tools.ps1`. De losse Cargo-tests gebruiken de bestanden in `tools\`. De [ontwikkelgids](ONTWIKKELEN.md) beschrijft de voorbereiding en de testomgeving.

1. Start een x64 Developer PowerShell zoals beschreven in [RELEASE.md](RELEASE.md). Werk vanuit de hoofdmap. Voer `.\scripts\build-release.ps1` uit. De bouw controleert de toolmanifesten en voert de tests, optimalisatie, verpakking en installatieproeven uit. Controleer het logboek [BUILD.md](../dist/BUILD.md) en de laatste controlesom.
2. Alleen de mediatests uitvoeren kan met `cargo test --locked --test engine -- --nocapture`. De generator `scripts/media-fixtures.ps1` gebruikt patronen en een zuivere testtoon. De server in de test luistert uitsluitend op 127.0.0.1 met een toegewezen tijdelijke poort. De 4K-proef biedt losse HEVC-, H.264- en AAC-sporen via DASH aan. De test controleert afmetingen, codecs, geluidsaanwezigheid en volledige decodering. De tweede test start tien taken, veroorzaakt een weigering en annulering en probeert beide opnieuw.
3. `cargo test --locked --test process` compileert een apart Windows-proces uit `tests/fixtures/process.rs`. Dit vervangt uitsluitend in de test de drie media-executables. Het maakt eigen onderliggende processen en geeft ook bewust onjuiste regels, paden, media en exitcodes terug. Het testharnas controleert het stoppen via proceshandles en bewaakt een onafhankelijk proces en een bestand buiten de werkmap.
4. `cargo test --locked --bin VideoHaler` test de venstercode zonder OS-venster. De proef tekent en tesselleert honderd rijen op twee venstergroottes onder twee thema's en drie schalingen. Andere proeven verwerken gecombineerde toetsen- en plakgebeurtenissen. Een renderproef meet geen leesbaarheid van een fysiek scherm.
5. `.\tests\update\test-updates.ps1 -Online` voert de twee aanvullende proeven met officiële releases uit. Zie [sleutelbeheer en herstel](../assets/keys/README.md). De lokale tests hebben een aparte openbare testsleutel. Er staat geen geheime sleutel in de repository.
6. Om een specifieke installatie te hertesten gebruik je `.\scripts\test-install.ps1 -Setup .\dist\VideoHaler-Setup-1.0.0-x64.exe`. De proef heeft een MSVC-releasebuild nodig om het proefpakket met een ouder versienummer samen te stellen. Gebruik de installatie- en vensterproeven na elkaar. Ze delen een aparte testsleutel in HKCU en de echte instantievergrendeling.

## Proef via het echte venster

Met Python 3 op de testmachine voert `.\scripts\gui-test.ps1 -Setup .\dist\VideoHaler-Setup-1.0.0-x64.exe` de setup uit onder een gemarkeerde tijdelijke map. Het start de app met een aparte locatie voor lokale voorkeuren, een lege testmap voor de resultaten en alleen System32 in PATH. Het script wijzigt geen globale omgevingsvariabelen. De app heeft zelf geen Python nodig.

- Plak de getoonde testlink via Ctrl+V. De query bevat een ampersand. Probeer dezelfde link tijdens de overdracht nogmaals. Eén rij hoort actief te zijn.
- Gebruik voor de proef met twee videosporen dezelfde server en het pad `/test.mpd`. Test Enter met automatisch plakken uit, daarna de plakknop en het contextmenu. Probeer dezelfde titel in audiomodus. Bevestig dat instellingen alleen op nieuwe taken doorwerken.
- Test meerdere regels met twee verschillende links, één herhaling en één ongeldige regel. Controleer de telling en annuleer. Start daarna nog een trage taak. Sluit het venster eerst met **Doorgaan met downloaden** en daarna met **Taken stoppen en afsluiten**.
- Na het sluiten verwerkt de controle de uitgeleverde bestanden met FFprobe en FFmpeg, stopt de tijdelijke HTTP-server en voert de verwijderaar uit. Het profiel en de gecontroleerde media blijven in de tijdelijke proefmap. Controleer dat geen gedeeltelijk resultaat is blijven staan.
- De optionele schakelaar `-InteractiveRemoval` start de verwijderwizard in plaats van de stille verwijderopdracht. Laat de optie om voorkeuren te wissen uit. De proef controleert de proefregistratie en de hashes van de instellingen, een onbekend bestand en de media na afloop.
- Gebruik voor externe proeven alleen een specifieke bron met expliciete downloadtoestemming en toegestane werkwijze. Houd geen geheime queryparameters of toegangsgegevens in het verslag bij.

## Nog afzonderlijk te doen op een schone VM

1. Maak een momentopname van een schone Windows 11 x64-VM met een standaardgebruiker. Controleer dat er geen Rust, Visual Studio, Python, FFmpeg, Deno of yt-dlp is geïnstalleerd. Noteer Windows-build en grafische driver. Kopieer alleen de setup en het verwachte SHA-256 via een vertrouwd overdrachtsmedium.
2. Koppel de netwerkadapter los. Vergelijk de bestandshash met `Get-FileHash`. Start de gewone setup zonder argumenten. Controleer Nederlandse teksten, installatie zonder elevatie, optionele bureaubladsnelkoppeling, Start, de vermelding in Geïnstalleerde apps en starten via het laatste scherm. Noteer elke waarschuwing. Laat beveiligingsinstellingen intact.
3. Controleer de standaardmap via de Windows-map Downloads en test licht, donker, 100%, 150% en 200%. Controleer met Tab en Shift+Tab de focus en bediening. Test de mapkiezer en herstart na het loskoppelen van een tweede beeldscherm.
4. Verbind voor de downloadproef alleen een geïsoleerd testnetwerk met een afzonderlijke server met de eigen testmedia. Installeer geen extra hulpmiddelen op de VM. Controleer afspelen van de H.264/AAC-MP4 met de standaardspeler. Gebruik de bouwmachine voor de onafhankelijke FFprobe-controle.
5. Voeg een herkenbaar vreemd bestand toe aan de installatiemap. Noteer SHA-256 van dit bestand, de voorkeuren en de testvideo. Voer een normale upgrade en via Geïnstalleerde apps een interactieve de-installatie uit. Controleer de hashes en herhaal vanuit de momentopname met stille opdrachten. Herstel na afloop de momentopname.

## Technische naslag

- De productieadapter gebruikt [Rust Command](https://doc.rust-lang.org/std/process/struct.Command.html), afzonderlijke argumenten en [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects). De eerste thread blijft geschorst tot de koppeling is gelukt.
- De standaardmap komt uit [SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath). De opslagtest behandelt tegelijk eindigende taken en herstel in een andere map.
- De [yt-dlp-opties](https://github.com/yt-dlp/yt-dlp/blob/2026.12.12/README.md), [EJS-configuratie](https://github.com/yt-dlp/yt-dlp/wiki/EJS) en [Deno-omgeving](https://docs.deno.com/runtime/reference/env_variables/) zijn gekoppeld aan de gepinde uitvoerbare bestanden. Zie `src/engine/adapter.rs` voor de volledige geteste sjablonen. De voortgang gebruikt JSON-regels met DL, de nabewerking PP en het pad FILE. Alleen stdout levert een eindpad. PP kan bij deze versie ook op stderr staan.
- [FFprobe](https://www.ffmpeg.org/ffprobe.html) leest de bron én het verwerkte bestand. De app controleert technische gegevens. De integratieproef decodeert bovendien het resultaat volledig.
- De [NSIS-scriptreferentie](https://nsis.sourceforge.io/Docs/Chapter4.html) beschrijft de instructies voor per-gebruikerinstallatie en stille uitvoering.
