# SC Bordcomputer

Windows-App, die die **Star Citizen 5.0 Game Telemetry** liest und Warnungen und Meldungen mit der **Windows-Sprachausgabe** ansagt. Alles läuft lokal auf dem PC.

Inoffizielles Fanprojekt, nicht mit Cloud Imperium Games verbunden.

## Download

Die fertige `sc-bordcomputer.exe` liegt unter **Releases**. Sie ist nicht signiert, deshalb kann Windows beim ersten Start warnen (**Weitere Informationen → Trotzdem ausführen**).

## Funktionen

- **Warnungen aus Bausteinen:** Auslöser (Sensor oder Ereignis) wählen und den Satz aus Text- und Sensor-Bausteinen zusammensetzen.
- **Standardmeldungen:** u. a. Begrüßung mit Shard-ID, Durst, Hunger, Schilde, Beschuss, Rakete und Quantumreise.
- **Sensoren:** alle Werte aus dem Spiel mit Live-Anzeige und Suche.
- **Stimme:** Windows-Stimme, Lautsprecher, Lautstärke und Tempo wählbar.

## Erste Schritte

1. Im Spiel unter **Optionen → Comms, VOIP, VR & Headtracking** *Game Telemetry* einschalten.
2. In der App unter **Einstellungen** die Passphrase eintragen oder erkennen lassen.
3. Unter **Warnungen** anpassen, was gesagt werden soll.

Beim Schließen läuft die App im Infobereich neben der Uhr weiter; beenden kannst du sie dort.

Einstellungen und Warnungen liegen unter `%APPDATA%\sc-bordcomputer`.

## Selbst bauen

Benötigt Node.js und Rust.

```powershell
npm install
```

```powershell
npm run tauri build -- --no-bundle
```
