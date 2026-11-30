# Sicherheit

404ME verarbeitet sehr persönliche Daten. Sicherheitslücken bitte **nicht** als öffentliches Issue melden, sondern über GitHub → *Security* → *Report a vulnerability* (private Meldung).

## Bedrohungsmodell (Kurzfassung)

| Bedrohung | Schutz |
|---|---|
| Gestohlenes oder geteiltes Gerät | Datenbank mit SQLCipher verschlüsselt, Schlüssel im Schlüsselbund des Betriebssystems; Datenordner mit Rechten 0700 |
| Mitgelesene Zugangsdaten | Mailpasswörter nur im Schlüsselbund, nie in Dateien oder Logs |
| Manipulierter Katalog (falsche Empfängeradresse) | Katalog im Binary eingebettet; Online-Updates nur mit gültiger minisign-Signatur |
| Bösartige Vorlage per Pull Request | Pflicht-Review für `templates/` und `catalog/` (CODEOWNERS) |
| Formular-Assistent lädt fremde Seiten | Eigenes Fenster ohne Zugriff auf App-Befehle (Tauri-Capabilities) |
| Telemetrie / Tracking | Gibt es nicht. Netzwerkzugriffe: dein Mailserver, ggf. Katalog-Update von GitHub, optional Suche auf freigegebenen Seiten |
