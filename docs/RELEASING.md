# Release process

1. Determine version and stage according to [VERSIONING.md](VERSIONING.md). A stage change (e.g. to `1.0.0-alpha.1`) only when all criteria of that stage are ticked off with evidence in `ROADMAP.md`.
2. Set the version in `Cargo.toml` (`workspace.package.version`), `app/package.json` and the CLI dependency `four04me-core`; update `PO-STATUS.md` (version, stage) and the status line in `README.md`; in `CHANGELOG.md` rename `[Unreleased]` to `[<version>] – <date>`. `tauri.conf.json` carries no version of its own.
3. `scripts/check-version.sh v<version>` must pass.
4. Tag: `git tag v<version> && git push origin v<version>`.
5. The `release.yml` action checks version and tag again and builds:
   - CLI binaries for macOS (arm64, x64), Linux (x64), Windows (x64),
   - desktop installers (dmg, msi/nsis, AppImage/deb) via `tauri-action`,
   - `catalog.json` and – if the secret `CATALOG_MINISIGN_KEY` is set – `catalog.json.minisig`.
6. Review and publish the draft release. Everything before 1.0.0 and every `-alpha`/`-beta`/`-rc` version is marked as a pre-release automatically.

## Setting up catalog signing (once, maintainers)

Online catalog updates are disabled until a public key is in the code.

1. Create a key pair locally: `minisign -G -p catalog.pub -s catalog.key` (set a password).
2. Store the secret key and password in the password manager and add them as GitHub secrets `CATALOG_MINISIGN_KEY` (content of `catalog.key`) and `CATALOG_MINISIGN_PASSWORD`. **Never commit them.**
3. Put the public key (second line of `catalog.pub`) into `crates/core/src/catalog.rs` at `CATALOG_PUBLIC_KEY` and release.

## Code signing of the desktop app

Without a signature macOS (Gatekeeper) and Windows (SmartScreen) show warnings. For signed builds add the secrets from the [Tauri documentation](https://v2.tauri.app/distribute/sign/) (`APPLE_CERTIFICATE`, `APPLE_ID`, … or the Windows certificate). Without these secrets the action builds unsigned installers.
