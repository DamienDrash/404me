# Release-Prozess

1. Version und Reifegrad nach [VERSIONING.md](VERSIONING.md) bestimmen. Ein Stufenwechsel (z. B. auf `1.0.0-alpha.1`) nur, wenn alle Kriterien der Stufe in `ROADMAP.md` mit Beleg abgehakt sind.
2. Version in `Cargo.toml` (`workspace.package.version`), `app/package.json` und bei der CLI-Abhängigkeit `four04me-core` setzen; `PO-STATUS.md` (Version, Reifegrad) und den Status-Satz im `README.md` anpassen; in `CHANGELOG.md` `[Unreleased]` in `[<version>] – <Datum>` umbenennen. `tauri.conf.json` trägt keine eigene Version.
3. `scripts/check-version.sh v<version>` muss grün sein.
4. Tag setzen: `git tag v<version> && git push origin v<version>`.
5. Die Action `release.yml` prüft Version und Tag erneut und baut:
   - CLI-Binaries für macOS (arm64, x64), Linux (x64), Windows (x64),
   - Desktop-Installer (dmg, msi/nsis, AppImage/deb) über `tauri-action`,
   - `catalog.json` und – wenn das Secret `CATALOG_MINISIGN_KEY` gesetzt ist – `catalog.json.minisig`.
6. Release-Entwurf prüfen und veröffentlichen. Alles vor 1.0.0 und jede `-alpha`/`-beta`/`-rc`-Version wird automatisch als Vorabversion (pre-release) markiert.

## Katalog-Signatur einrichten (einmalig, Maintainer)

Online-Katalog-Updates sind abgeschaltet, bis ein öffentlicher Schlüssel im Code steht.

1. Lokal ein Schlüsselpaar erzeugen: `minisign -G -p catalog.pub -s catalog.key` (Passwort vergeben).
2. Geheimen Schlüssel und Passwort im Passwortmanager ablegen und als GitHub-Secrets `CATALOG_MINISIGN_KEY` (Inhalt von `catalog.key`) und `CATALOG_MINISIGN_PASSWORD` hinterlegen. **Nie committen.**
3. Den öffentlichen Schlüssel (zweite Zeile von `catalog.pub`) in `crates/core/src/catalog.rs` bei `CATALOG_PUBLIC_KEY` eintragen und releasen.

## Code-Signatur der Desktop-App

Ohne Signatur warnen macOS (Gatekeeper) und Windows (SmartScreen). Für signierte Builds die Secrets aus der [Tauri-Dokumentation](https://v2.tauri.app/distribute/sign/) hinterlegen (`APPLE_CERTIFICATE`, `APPLE_ID`, … bzw. Windows-Zertifikat). Ohne diese Secrets baut die Action unsignierte Installer.
