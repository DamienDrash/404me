# Package managers

The manifests in [`packaging/`](../packaging) are generated per release by
`scripts/packaging/generate.py <tag>` from the release's own `SHA256SUMS`, and installed and run on
real macOS, Linux and Windows machines by the `Packages` workflow
([`.github/workflows/packaging.yml`](../.github/workflows/packaging.yml)). Do not edit them by hand.

| Manager | What | File | Where it is published |
|---|---|---|---|
| Homebrew formula | command line and MCP server, macOS (arm64, x64) and Linux x64 | `homebrew/Formula/four04me.rb` | tap [`DamienDrash/homebrew-tap`](https://github.com/DamienDrash/homebrew-tap) |
| Homebrew cask | desktop app for macOS (notarized, universal DMG) | `homebrew/Casks/404me.rb` | same tap |
| winget | desktop app for Windows (NSIS installer, per user) | `winget/<version>/` | pull request to `microsoft/winget-pkgs` |
| Scoop | command line and MCP server for Windows | `scoop/404me.json` | bucket [`DamienDrash/scoop-bucket`](https://github.com/DamienDrash/scoop-bucket) |

## Why an own tap and bucket

- **homebrew-core / homebrew-cask** only take software that is notable (stars, forks, users) and,
  for formulae, a stable version built from source. 404ME is an alpha. A tap has no such rule.
- **Scoop main / extras** likewise expect established, stable software. A bucket is a plain Git
  repository; Scoop can even install the manifest straight from its URL.
- **winget-pkgs** accepts pre-releases and new publishers. Every submission is checked by
  Microsoft's pipeline (installer scan, silent install). The Windows installer is not code-signed
  yet, so SmartScreen warns on first start; winget does not require a signature.

## Publishing (maintainer)

Tap and bucket exist since 2026-12-01. Each has its own workflow that installs from it exactly as users do (weekly and on every push).

Per release, after `generate.py` and a green `Packages` run:

- **Homebrew:** copy `packaging/homebrew/Formula/four04me.rb` and `Casks/404me.rb` into the tap and push. Users run
  `brew install damiendrash/tap/four04me` (command line; Homebrew formula names cannot start with a digit) or `brew install --cask damiendrash/tap/404me` (app). Homebrew may ask them to `brew trust damiendrash/tap` first.
- **Scoop:** copy `packaging/scoop/404me.json` into the bucket's `bucket/` folder and push. Users run
  `scoop bucket add 404me https://github.com/DamienDrash/scoop-bucket` and `scoop install 404me/404me`.
  Without the bucket: `scoop install https://raw.githubusercontent.com/DamienDrash/404me/main/packaging/scoop/404me.json`.
- **winget:** open a pull request to `microsoft/winget-pkgs` that adds
  `manifests/d/DamienDrash/404ME/<version>/` with the four files from `packaging/winget/<version>/`
  (for example with `wingetcreate submit packaging/winget/<version>`). Users then run
  `winget install DamienDrash.404ME`.

## Notes

- winget: the `Packages` workflow validates the manifest with `winget validate` and runs the installer with `/S`, as winget does (installs per user to `%LOCALAPPDATA%\404ME`, uninstall key `404ME`). `winget install --manifest` itself stalled on the GitHub runner after a successful download and hash check; Microsoft's own pipeline tests the submission again.

- The cask uses the notarized DMG; Homebrew refuses casks that fail Gatekeeper. A release without
  Apple signing would make `generate.py` fall back to the unsigned DMG and say so – do not publish
  that cask.
- `brew uninstall --zap` removes the app's data folders, including the encrypted database. The
  database key in the login keychain (service `404ME`) stays.
- Scoop's `checkver` reads the newest release including pre-releases, because GitHub's "latest"
  skips them.

## Container

Every published release is also a container image, `ghcr.io/damiendrash/404me`, with the released command line program (checked against `SHA256SUMS`) that starts `404me mcp`. Tags: the version without `v` (for example `1.0.0-rc.1`); `latest` only for stable releases.

A container has no keychain, so the database key comes from `FOUR04ME_DB_KEY` (64 hex characters, for example from `openssl rand -hex 32`). Keep the key safe: it is the only way to open the data. The image holds no key and no database; on the first start it creates the encrypted database in `/data` with your key. Keep `/data` in a volume:

```bash
docker run -i --rm -v 404me-data:/data -e FOUR04ME_DB_KEY=<64 hex characters> ghcr.io/damiendrash/404me:1.0.0-rc.1
```

Other commands work the same way, for example `… ghcr.io/damiendrash/404me:1.0.0-rc.1 status`.

The image is built from `packaging/docker/Dockerfile`. The `Container` workflow builds it on every change, checks the MCP handshake and that the data in the volume opens only with the right key, and on a published release pushes it to ghcr.io (manually: run the workflow with the release tag). Registries that test MCP servers automatically, such as Glama, build their own image with the same steps. When the release changes, update `VERSION` in the Dockerfile; it is the default for local builds (`docker build -t 404me packaging/docker`).
