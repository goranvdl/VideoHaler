<p align="center">
  <img src="assets/VideoHaler.png" alt="" width="80">
</p>

<h1 align="center">VideoHaler</h1>

<p align="center">
  Bewaar een video of alleen het geluid op je Windows-pc.<br>
  Plak een link, volg de voortgang en open het resultaat direct vanuit de wachtrij.
</p>

<p align="center">
  <strong><a href="https://github.com/goranvdl/VideoHaler/releases/download/v1.0.0/VideoHaler-Setup-1.0.0-x64.exe">Download voor Windows 11 x64</a></strong> ·
  <a href="https://github.com/goranvdl/VideoHaler/releases/tag/v1.0.0">Versie 1.0.0</a> ·
  <a href="docs/GEBRUIK.md">Handleiding</a> ·
  <a href="docs/GEBRUIK.md#problemen-oplossen">Problemen oplossen</a>
</p>

<p align="center">
  <img src="dist/screenshots/10-parallel.jpg" alt="VideoHaler met twee actieve downloads en een derde video in de wachtrij" width="680">
</p>

## Aan de slag

1. **Download de setup.** Meld je aan bij GitHub met toegang tot deze privérepo. Kies onder [Releases → v1.0.0 → Assets](https://github.com/goranvdl/VideoHaler/releases/tag/v1.0.0) het bestand **VideoHaler-Setup-1.0.0-x64.exe** (146,1 MiB). De zipbestanden zijn voor ontwikkelaars.
2. **Installeer voor je eigen account.** Controleer het bestand zoals hieronder beschreven en dubbelklik erop. De installatie kan offline en zonder beheerdersrechten. Alle hulpmiddelen zijn inbegrepen.
3. **Kopieer een videolink.** Open VideoHaler via Start. Kies **Video** of **Alleen audio** en druk op <kbd>Ctrl</kbd> + <kbd>V</kbd>. Standaard begint de download meteen.
4. **Open je bestand.** Wacht op **Voltooid** en klik op **Bestand openen** of **In Verkenner tonen**. De standaardmap is **Downloads**.

> [!IMPORTANT]
> Deze persoonlijke testversie is niet digitaal ondertekend. Windows kan een onbekende uitgever melden. Controleer de herkomst en de SHA-256 voordat je de setup uitvoert. Stop bij een afwijking.

<details>
<summary><strong>De download controleren met PowerShell</strong></summary>

Open de map met het gedownloade bestand in Verkenner. Klik met rechts in de map, kies **Openen in Terminal** en voer in PowerShell het volgende uit.

```powershell
$bestand = '.\VideoHaler-Setup-1.0.0-x64.exe'
$verwacht = '8b2c08828b57d6018345d19169a9fb3cf7183ea049c488c3214d8de1840a2b5d'
(Get-FileHash -LiteralPath $bestand -Algorithm SHA256 -ErrorAction Stop).Hash -eq $verwacht
```

Bij `True` is de inhoud gelijk aan de gecontroleerde setup van versie 1.0.0. Bij `False` open je het bestand niet. Controleer bij een fout of de bestandsnaam en map kloppen. De [volledige lijst met SHA-256-waarden](https://github.com/goranvdl/VideoHaler/releases/download/v1.0.0/SHA256SUMS.txt) hoort bij deze specifieke uitgave.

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

Het script haalt de vastgelegde hulpmiddelen op, controleert de bestanden en voert rustfmt, Clippy, tests, de releasebouw en een geïsoleerde installatieproef uit. De setup verschijnt in `dist\`. Een gewone Git-clone bevat de code en de testbewijzen. De uitvoerbare bestanden staan bij [Releases](https://github.com/goranvdl/VideoHaler/releases).

| Meer weten over | Lees verder |
| --- | --- |
| De broncode, de route van een download en lokaal ontwikkelen | [Ontwikkelgids](docs/ONTWIKKELEN.md) |
| De Windows-build, reparatie, ondertekening en bronarchieven | [Releasebeheer](docs/RELEASE.md) |
| Zelf de tests uitvoeren en de resultaten van versie 1.0.0 | [Testprotocol](docs/TESTEN.md) · [Testverslag](dist/TESTVERSLAG.md) · [Bouwlog](dist/BUILD.md) |
| Verificatie en herstel van yt-dlp | [Sleutelbeheer](assets/keys/README.md) |
| Licenties en nog uit te voeren controles voor verspreiding | [Meegeleverde software](THIRD_PARTY_NOTICES.md) |

Deze privé-uitgave is bedoeld voor persoonlijk gebruik. Voor de eigen code en het pictogram is geen distributielicentie toegekend.
