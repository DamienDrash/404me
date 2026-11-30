# Release-Prozess

1. `CHANGELOG.md` und Version in `Cargo.toml` (`workspace.package.version`) sowie `app/src-tauri/tauri.conf.json` anheben.
2. Tag setzen: `git tag v0.2.0 && git push --tags`.
3. Die Action `release.yml` baut:
   - CLI-Binaries für macOS (arm64, x64), Linux (x64), Windows (x64),
   - Desktop-Installer (dmg, msi/nsis, AppImage/deb) über `tauri-action`,
   - `catalog.json` und – wenn das Secret `CATALOG_MINISIGN_KEY` gesetzt ist – `catalog.json.minisig`.
4. Release-Entwurf prüfen und veröffentlichen.

## Katalog-Signatur einrichten (einmalig, Maintainer)

Online-Katalog-Updates sind abgeschaltet, bis ein öffentlicher Schlüssel im Code steht.

1. Lokal ein Schlüsselpaar erzeugen: `minisign -G -p catalog.pub -s catalog.key` (Passwort vergeben).
2. Geheimen Schlüssel und Passwort im Passwortmanager ablegen und als GitHub-Secrets `CATALOG_MINISIGN_KEY` (Inhalt von `catalog.key`) und `CATALOG_MINISIGN_PASSWORD` hinterlegen. **Nie committen.**
3. Den öffentlichen Schlüssel (zweite Zeile von `catalog.pub`) in `crates/core/src/catalog.rs` bei `CATALOG_PUBLIC_KEY` eintragen und releasen.

## Code-Signatur der Desktop-App

Ohne Signatur warnen macOS (Gatekeeper) und Windows (SmartScreen). Für signierte Builds die Secrets aus der [Tauri-Dokumentation](https://v2.tauri.app/distribute/sign/) hinterlegen (`APPLE_CERTIFICATE`, `APPLE_ID`, … bzw. Windows-Zertifikat). Ohne diese Secrets baut die Action unsignierte Installer.
