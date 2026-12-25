# Vertrouwen in yt-dlp-updates

De [officiële installatie-instructies](https://github.com/yt-dlp/yt-dlp/blob/2026.12.12/README.md#release-files) verwijzen naar de openbare OpenPGP-sleutel uit de repository van yt-dlp. De gebundelde sleutel in `yt-dlp.asc` komt uit [release 2026.12.12](https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.12.12/public.key). Het bestand is byte voor byte gelijk aan de [sleutel uit 2025.10.22](https://raw.githubusercontent.com/yt-dlp/yt-dlp/2025.10.22/public.key).

| Controle | Waarde |
|---|---|
| Vingerafdruk primaire sleutel | `AC0C BBE6 848D 6A87 3464 AF4E 57CF 6593 3B5A 7581` |
| SHA-256 van het oorspronkelijke ASCII-bestand met LF | `45d6b415928b5f3e228b461fa9e6d7eb56a824931c785ece00279a06c7a6d6e5` |
| OpenPGP-bibliotheek | rPGP, crate `pgp` 0.23.1 in `Cargo.lock` |

Tijdens de bouw is de vingerafdruk met PGPy en rPGP gecontroleerd. De productieverificatie in `src/update/verify.rs` controleert de sleutelbindingen en de binaire handtekening van de primaire sleutel over de ongewijzigde bytes van `SHA2-256SUMS`. Alleen één exacte vermelding van `yt-dlp.exe` geldt. Daarna volgen de SHA-256- en Windows x64-controle van het programma.

## Veilige vervanging

1. Bekijk de aankondiging van de maintainer en controleer de volledige nieuwe vingerafdruk langs een onafhankelijk vertrouwd kanaal. Verifieer een eventuele overgangsverklaring met de bestaande sleutel. Houd bij twijfel de oude pin en blokkeer de update.
2. Lever bij een bevestigde sleutelwissel een nieuwe installatie uit. Vervang eerst de openbare sleutel, de vaste vingerafdruk in `src/update/verify.rs`, de vermelding in `installer/toolchain.json` en dit document. De runtime neemt nooit een via de update aangeleverde sleutel over.
3. Vervang de testmanifesten en handtekeningen in `tests/update` met originele bytes. Werk de versies en controlewaarden in de tests en het hulpscript bij. Test ook wat er gebeurt met reeds geïnstalleerde updates. Een update die onder de nieuwe pin ongeldig is, moet terugvallen op de geldige meegeleverde basis.
4. Controleer het releasepakket met de normale bouwopdracht en herhaal de herstelproef. Beoordeel fouten bij GitHub-wijzigingen aan assetnamen of CDN-paden expliciet voordat je de toegestane downloadlocaties wijzigt.

## Herhaalbare controles

Na het voorbereiden van de tools, vanuit de projectmap met de MSVC-bouwomgeving actief, draaien de lokale tests met `cargo test --locked --lib update::`. De aparte testsleutel in `tests/update/test.asc` hoort bij het synthetische paar `fake.sums` en `fake.sig`. De tests controleren dat de productiecode deze ondertekenaar weigert. De privésleutel is niet opgeslagen. De drie testbestanden worden alleen gecompileerd voor tests.

De opdracht `.\tests\update\test-updates.ps1` gebruikt ook de vorige officiële versie 2026.12.06. Bij een lege cache haalt het script de vastgelegde executable eenmalig op. De proef zet in een tijdelijk profiel twee echte, ondertekende updates klaar, wisselt van versie, test terugzetten, vervangt een volledig pakket door dat van een andere ondertekende versie en beschadigt de actieve kopie om automatisch herstel te toetsen. De oude basisversie 2026.11.23 is in deze proef een versienummer. Beide actieve programma's zijn echte releases.

Met `.\tests\update\test-updates.ps1 -Online` volgt ook de productiecontrole tegen GitHub. Deze wisselt van 2026.12.06 naar de actuele stabiele uitgave en herstelt daarna 2026.12.06. De proef gebruikt geen externe video. De compatibiliteitsproef verwerkt de tien bytes van “VideoHaler” via een data-URI en controleert de werkelijke JSON-berichten voor `DL`, `PP` en `FILE`.
