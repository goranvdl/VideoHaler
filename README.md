<p align="center">
  <img src="assets/VideoHaler.png" alt="" width="80">
</p>

<h1 align="center">VideoHaler</h1>

<p align="center">
  Bewaar een video of alleen het geluid op je Windows-pc.<br>
  Plak een link, volg de voortgang en open het resultaat direct vanuit de wachtrij.
</p>

<p align="center">
  <strong><a href="docs/ONTWIKKELEN.md">Bouwen voor Windows 11 x64</a></strong> ·
  <a href="dist/TESTVERSLAG.md">Testverslag 1.0.0</a> ·
  <a href="docs/GEBRUIK.md">Handleiding</a> ·
  <a href="docs/GEBRUIK.md#problemen-oplossen">Problemen oplossen</a>
</p>

<p align="center">
  <img src="dist/screenshots/10-parallel.jpg" alt="VideoHaler met twee actieve downloads en een derde video in de wachtrij" width="680">
</p>

> [!NOTE]
> **Versie 1.0.0** · De broncode staat hier openbaar. De Windows-installer is nog een concept. Wil je VideoHaler zelf testen? De [ontwikkelgids](docs/ONTWIKKELEN.md) leidt je van een lege map naar een lokale setup.

## Aan de slag

1. **Bouw de setup.** Volg [Zelf bouwen en testen](#zelf-bouwen-en-testen). Na een geslaagde bouw vind je `VideoHaler-Setup-1.0.0-x64.exe` en de bijbehorende controlesommen in `dist\`.
2. **Installeer voor je eigen account.** Controleer het bestand zoals hieronder beschreven en dubbelklik erop. De installatie kan offline en zonder beheerdersrechten. Alle hulpmiddelen zijn inbegrepen.
3. **Kopieer een videolink.** Open VideoHaler via Start. Kies **Video** of **Alleen audio** en druk op <kbd>Ctrl</kbd> + <kbd>V</kbd>. Standaard begint de download meteen.
4. **Open je bestand.** Wacht op **Voltooid** en klik op **Bestand openen** of **In Verkenner tonen**. De standaardmap is **Downloads**.

> [!IMPORTANT]
> De standaardbuild is niet digitaal ondertekend. Windows kan een onbekende uitgever melden. Controleer de herkomst en de SHA-256 voordat je de setup uitvoert. Stop bij een afwijking.

<details>
<summary><strong>Je eigen setup controleren met PowerShell</strong></summary>

Open PowerShell in de hoofdmap van het project. Vergelijk de setup met de controlesom die dezelfde bouw heeft opgeleverd.

```powershell
$naam = 'VideoHaler-Setup-1.0.0-x64.exe'
$regel = Get-Content .\dist\SHA256SUMS.txt | Where-Object { $_.EndsWith("  $naam") }
if (@($regel).Count -ne 1) { throw 'Geen unieke controlesom voor de setup gevonden.' }
$verwacht = ($regel -split '  ', 2)[0]
(Get-FileHash -LiteralPath ".\dist\$naam" -Algorithm SHA256 -ErrorAction Stop).Hash -eq $verwacht
```

Bij `True` komt de inhoud overeen met de geregistreerde controlesom. Bij `False` open je het bestand niet. Controleer bij een fout of de bestandsnaam en map kloppen. De hash uit het [testverslag](dist/TESTVERSLAG.md) hoort bij de oorspronkelijke proef. Een nieuwe build kan een andere hash hebben.

</details>

## Veelgebruikte instellingen

| Ik wil… | Zo werkt het |
| --- | --- |
| De beste beschikbare video | Laat **Beste kwaliteit** aan. VideoHaler voegt beeld en geluid samen en bewaart het beeld zonder hercodering. MP4 heeft de voorkeur. Soms krijg je de keuze voor MKV. |
| De resolutie begrenzen | Kies onder **Instellingen → Downloads** maximaal 720p, 1080p, 1440p of 2160p. Kleinere video's blijven op hun oorspronkelijke resolutie. |
| Alleen geluid | Kies **Alleen audio** vóór het plakken. Standaard krijg je M4A. Je kunt ook MP3 of het originele audioformaat kiezen. |
| Meerdere video's opslaan | Plak één link per regel en bevestig de geldige links. Standaard lopen twee taken tegelijk. Je kunt dit instellen op één tot vier. |
| Zelf bepalen wanneer de download begint | Zet **Automatisch starten bij plakken** uit. Controleer de link en druk op <kbd>Enter</kbd>. |
| Een website opnieuw proberen na een wijziging | Kies **Instellingen → Onderhoud → Nu controleren** voor een update van yt-dlp. De app zelf, FFmpeg en Deno werk je bij met een nieuwe setup. |

De [handleiding met schermafbeeldingen](docs/GEBRUIK.md) behandelt ook een andere downloadmap, annuleren, foutmeldingen, herstel en verwijderen.

## Bronnen en privacy

Gebruik alleen links die je met toestemming en volgens de voorwaarden van de bron mag downloaden. VideoHaler verwerkt losse video's. Afspeellijsten, kanalen en live-uitzendingen vallen buiten de app. Siteondersteuning hangt af van yt-dlp en kan veranderen. De externe proef voor deze versie is uitgevoerd met Wikimedia Commons. YouTube, Vimeo en TikTok zijn niet live getest.

VideoHaler vraagt geen inloggegevens, importeert geen browsercookies en bewaart geen downloadgeschiedenis. Websites en mediaservers ontvangen de aanvragen. Automatische controles voor yt-dlp gebruiken GitHub en zijn uit te zetten. Lees meer over [privacy en lokale bestanden](docs/GEBRUIK.md#privacy-en-verwijderen).

## Zelf bouwen en testen

De app is geschreven in Rust met egui. Op een Windows x64-bouwmachine heb je PowerShell 7.4 of hoger, de C++ Build Tools, een Windows SDK, Git en rustup nodig. Richt eerst de [x64 Developer PowerShell en de vastgelegde Rust-versie](docs/RELEASE.md#eenmalig-op-de-bouwmachine) in. Gebruik daarna vanuit de hoofdmap één opdracht.

```powershell
.\scripts\build-release.ps1
```

Het script haalt de vastgelegde hulpmiddelen op, controleert de bestanden en voert rustfmt, Clippy, tests, de releasebouw en een geïsoleerde installatieproef uit. De setup verschijnt in `dist\`. Een gewone Git-clone bevat de code en de testbewijzen. De eerste bouw heeft internet nodig.

| Meer weten over | Lees verder |
| --- | --- |
| De broncode, de route van een download en lokaal ontwikkelen | [Ontwikkelgids](docs/ONTWIKKELEN.md) |
| De Windows-build, reparatie, ondertekening en bronarchieven | [Releasebeheer](docs/RELEASE.md) |
| Zelf de tests uitvoeren en de resultaten van versie 1.0.0 | [Testprotocol](docs/TESTEN.md) · [Testverslag](dist/TESTVERSLAG.md) · [Bouwlog](dist/BUILD.md) |
| Verificatie en herstel van yt-dlp | [Sleutelbeheer](assets/keys/README.md) |
| Licenties en nog uit te voeren controles voor verspreiding | [Meegeleverde software](THIRD_PARTY_NOTICES.md) |

## Licenties

Dit project is bedoeld voor persoonlijk gebruik. Voor de eigen code en het pictogram is geen gebruiks- of distributielicentie toegekend. De onderdelen van derden behouden hun eigen [licenties](THIRD_PARTY_NOTICES.md). De [controles voor verdere verspreiding](docs/RELEASE.md#bronarchief-en-voorwaarden-voor-verspreiding) zijn nog niet afgerond.
