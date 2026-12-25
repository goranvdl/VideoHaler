# VideoHaler 1.1.0 · automatische bouwcontrole

Publieke preview zonder meegeleverde hulpmiddelen. De app haalt de vier gecontroleerde hulpmiddelen bij het eerste gebruik op of gebruikt bestaande, gecontroleerde bestanden in tools.

Gestart 2026-12-25 09:21:44Z, afgerond 2026-12-25 09:23:35Z.
Microsoft Windows NT 10.0.26300.0, x64, PowerShell 7.6.9, Rust 1.101.0.

Toolverificatie, rustfmt, Clippy, tests, releasebuild en NSIS zijn geslaagd.
De installatieproef gebruikte een tijdelijke map en een geïsoleerde HKCU-sleutel op de bouwmachine. Voor het oude pakket is dezelfde app met een ouder installatieversienummer gebruikt.
Handmatige controles en de schone VM vallen buiten deze automatische proef.

## Cargo

- test result: ok. 30 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 12.06s
- test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
- test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 43.92s
- test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.66s
- test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Windows-installatie

- Stille installatie van installerproef-70df816b14f0484386451ccfcf3d0811.exe geeft 0 (waargenomen 0).
- Registratie van versie 0.9.9 en geciteerde verwijderopdrachten.
- Eén snelkoppeling in Start en geen ongevraagde bureaubladsnelkoppeling.
- De geïnstalleerde app is een x64-programma.
- Publieke installatie bevat geen hulpmiddelen.
- Stille installatie van VideoHaler-Setup-1.1.0-x64.exe geeft 32 (waargenomen 32).
- Stille installatie van VideoHaler-Setup-1.1.0-x64.exe geeft 5 (waargenomen 5).
- Registratie van versie 0.9.9 en geciteerde verwijderopdrachten.
- Eén snelkoppeling in Start en geen ongevraagde bureaubladsnelkoppeling.
- De geïnstalleerde app is een x64-programma.
- Publieke installatie bevat geen hulpmiddelen.
- Na een geblokkeerde bestandswissel zijn de vorige app en pakketversie intact.
- Stille installatie van VideoHaler-Setup-1.1.0-x64.exe geeft 0 (waargenomen 0).
- Registratie van versie 1.1.0 en geciteerde verwijderopdrachten.
- Eén snelkoppeling in Start en geen ongevraagde bureaubladsnelkoppeling.
- De geïnstalleerde app is een x64-programma.
- Publieke installatie bevat geen hulpmiddelen.
- Lokale eerste start via de productiecode, 4K met AAC en M4A volledig gedecodeerd in de proefinstallatie.
- Stille installatie van VideoHaler-Setup-1.1.0-x64.exe geeft 0 (waargenomen 0).
- Registratie van versie 1.1.0 en geciteerde verwijderopdrachten.
- Eén snelkoppeling in Start en geen ongevraagde bureaubladsnelkoppeling.
- De geïnstalleerde app is een x64-programma.
- De vier hulpmiddelen hebben de verwachte SHA-256.
- Stil verwijderen is voltooid. App, vier hulpmiddelen, testsleutel en snelkoppeling zijn weg.
- Ongewijzigd na upgrade, reparatie, herinstallatie en verwijderen, extra.txt SHA-256 D73C72B404664261A74DA7265C1900C15FCF7E75752416608EE034892E508240.
- Ongewijzigd na upgrade, reparatie, herinstallatie en verwijderen, settings.json SHA-256 7B432CB176A678DF6B8E548EF4B48D0D947D93FDB58790B48FDA77FA267639A1.
- Ongewijzigd na upgrade, reparatie, herinstallatie en verwijderen, Kleuren 🎬.mp4 SHA-256 6E659471F48007C13A06595E03486D7A84080B0AF816BDF58F08D7EA14A39CA3.
- Ongewijzigd na upgrade, reparatie, herinstallatie en verwijderen, onbekend.exe SHA-256 193E7A4613C2D518C6CB906B0378D81CD953E45B70A4199DC2D750F796171C82.
