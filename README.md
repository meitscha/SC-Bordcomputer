# SC Bordcomputer

Windows-App, die die **Star Citizen 5.0 Game Telemetry** liest und Warnungen und Meldungen **vollautomatisch** mit der **Windows-Sprachausgabe** ansagt. Alles läuft lokal auf dem PC.

Inoffizielles Fanprojekt, nicht mit Cloud Imperium Games verbunden.

## Download

Die fertige `sc-bordcomputer.exe` liegt unter **Releases**. Sie ist nicht signiert, deshalb kann Windows beim ersten Start warnen (**Weitere Informationen → Trotzdem ausführen**).

## Funktionen

- **Warnungen aus Bausteinen:** Auslöser (Sensor oder Ereignis) wählen und den Satz aus Text- und Sensor-Bausteinen zusammensetzen.
- **Bedingungen:** beim Auswählen eines Sensors ist die übliche Bedingung schon vorausgefüllt; mit **+ und** kommen weitere dazu, auch zu einem anderen Sensor (z. B. „Höhe über Grund unter 200 und Fahrwerk ist gleich Eingefahren“).
- **Verzögerung:** eine Warnung kann ein paar Sekunden warten. Erholt sich der Wert in der Wartezeit, kommt keine Ansage.
- **Sperrzeit:** so viele Sekunden bleibt dieselbe Warnung danach still, einstellbar je Warnung (Standard: 30 bei Sensoren, 0 bei Ereignissen).
- **Standardmeldungen:** Begrüßung mit Shard-Region und Ort (nach 3 Sekunden), Gesundheit und Durst unter 20 %, Rakete, Beschuss und Quantumreise (Start mit Flugzeit in Minuten und kurz vor Ankunft).
- **Auf Standard zurücksetzen:** ein Knopf stellt die Standardmeldungen wieder her (eigene Warnungen werden dabei gelöscht, mit Rückfrage).
- **Tasten für Warnungen:** jede Warnung kann ein eigenes Tastenkürzel bekommen und wird dann auf Knopfdruck mit den aktuellen Werten angesagt, auch während das Spiel im Vordergrund ist.
- **Sensoren:** alle Werte aus dem Spiel mit Live-Anzeige und Suche.
- **Stimme:** Windows-Stimmen oder die eingebauten Phonon-Stimmen; Ein/Aus auch per Tastenkürzel oder Menü neben der Uhr, Lautsprecher, Lautstärke und Tempo wählbar.
- **Programm:** Autostart mit Windows (still, ohne Startbild und Fenster); beim Minimieren bleibt nur das Symbol neben der Uhr; Prüfung auf neue Versionen beim Start (abschaltbar), per Klick auf die Versionsnummer oder über dieses Symbol, auf Wunsch mit automatischem Update und Installation nach AppData (Verknüpfung auf Desktop und im Startmenü).

## Mitgelieferte Stimmen

Die fertige App kann **Phonon 40m German** von [Gradium](https://huggingface.co/gradium/phonon-40m-de) und 13 deutsche Stimmen aus [phonon-voices](https://huggingface.co/gradium/phonon-voices) enthalten, beides unverändert. Das Modell steht unter [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/), die Stimmen laut Anbieterseite unter Apache 2.0; zusammen also **nur nicht kommerzielle Nutzung**. Die Modelldateien liegen im Ordner [`phonon-modell`](phonon-modell) (Hinweise in [LIZENZ.md](phonon-modell/LIZENZ.md)); wer selbst baut, legt zusätzlich die 13 Stimmdateien in `phonon-modell/voices`. Laufzeit: [ptts](https://github.com/gradium-ai/xn-ptts) (MIT/Apache-2.0).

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
