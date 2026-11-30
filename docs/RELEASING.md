# Release process

1. Determine version and stage according to [VERSIONING.md](VERSIONING.md). A stage change (e.g. to `1.0.0-alpha.1`) only when all criteria of that stage are ticked off with evidence in `ROADMAP.md`.
2. Set the version in `Cargo.toml` (`workspace.package.version`), `app/package.json` and the CLI dependency `four04me-core`; update `PO-STATUS.md` (version, stage) and the status line in `README.md`; in `CHANGELOG.md` rename `[Unreleased]` to `[<version>] – <date>`. `tauri.conf.json` carries no version of its own.
3. `scripts/check-version.sh v<version>` must pass.
4. Tag: `git tag v<version> && git push origin v<version>`.
5. The `release.yml` action checks version and tag again and builds:
   - CLI binaries for macOS (arm64, x64), Linux (x64), Windows (x64),
   - desktop installers (dmg, msi/nsis, AppImage/deb) via `tauri-action`,
   - `catalog.json` and – if the secret `CATALOG_MINISIGN_KEY` is set – `catalog.json.minisig`,
   - one `*.buildinfo.txt` per CLI target (toolchain, flags, `SOURCE_DATE_EPOCH`),
   - after all of the above: `SHA256SUMS` over every asset of the release, plus GitHub build-provenance attestations for every asset.
6. Check that `SHA256SUMS` is attached and lists every asset (a re-run of a single build job does **not** refresh it – re-run the *Checksums and provenance* job afterwards). Then review and publish the draft release. Everything before 1.0.0 and every `-alpha`/`-beta`/`-rc` version is marked as a pre-release automatically.

## Dry run (no release)

Before the first tag – and whenever the release workflow changes – start it by hand: **Actions → Release → Run workflow** (or `gh workflow run release.yml --ref main`). A dry run builds exactly what a tag would build, with the same reproducibility settings, but publishes nothing: no draft release, no attestation. The installers, CLI tarballs, buildinfo files, `catalog.json` and a `SHA256SUMS` over all of them are attached to the run as artifacts; file names carry `dryrun-<commit>` instead of a tag. The version check runs without a tag. Download the installer for your system from the run, install it and start it once – that is the A3 check without a release.

## Setting up catalog signing (once, maintainers)

Online catalog updates are disabled until a public key is in the code.

1. Create a key pair locally: `minisign -G -p catalog.pub -s catalog.key` (set a password).
2. Store the secret key and password in the password manager and add them as GitHub secrets `CATALOG_MINISIGN_KEY` (content of `catalog.key`) and `CATALOG_MINISIGN_PASSWORD`. **Never commit them.**
3. Put the public key (second line of `catalog.pub`) into `crates/core/src/catalog.rs` at `CATALOG_PUBLIC_KEY` and release.

## Code signing of the desktop app

Without a signature macOS (Gatekeeper) and Windows (SmartScreen) show warnings. For signed builds add the secrets from the [Tauri documentation](https://v2.tauri.app/distribute/sign/) (`APPLE_CERTIFICATE`, `APPLE_ID`, … or the Windows certificate). Without these secrets the action builds unsigned installers.

## Build integrity

`release.yml` hardens every build:

- `cargo build --locked` (CLI, catalog) and `cargo fetch --locked` before the Tauri build, plus a check that the build left `Cargo.lock` untouched – exactly the committed dependency versions are used.
- `SOURCE_DATE_EPOCH` is set to the commit time of the tagged commit.
- `RUSTFLAGS=--remap-path-prefix=<checkout>=/build --remap-path-prefix=<cargo home>=/cargo`, so runner paths do not end up in the binaries.
- CLI tarballs are written deterministically (sorted entries, owner 0, mtime = `SOURCE_DATE_EPOCH`, no gzip timestamp).
- The job *Checksums and provenance* downloads all assets of the draft release, writes `SHA256SUMS`, creates build-provenance attestations (`actions/attest-build-provenance`) for every asset and for `SHA256SUMS`, and uploads `SHA256SUMS`.

## Verifying a release

Download the assets you want and `SHA256SUMS` into one folder.

**Checksums**

```sh
# Linux
sha256sum --check --ignore-missing SHA256SUMS
# macOS
shasum -a 256 --check --ignore-missing SHA256SUMS
```

```powershell
# Windows (PowerShell): compare with the line for the file in SHA256SUMS
Get-FileHash .\404me-v1.2.3-x86_64-pc-windows-msvc.tar.gz -Algorithm SHA256
```

Every line must say `OK`. A checksum only proves the file matches what the release lists; the attestation proves who built it.

**Provenance attestation** (GitHub CLI ≥ 2.49):

```sh
gh attestation verify 404me-v1.2.3-aarch64-apple-darwin.tar.gz --repo DamienDrash/404me
gh attestation verify SHA256SUMS --repo DamienDrash/404me
```

The output names the workflow (`.github/workflows/release.yml`), the tag and the commit the file was built from. Verification fails for files that were not produced by this repository's release workflow.

**Catalog signature** (once a catalog key is configured):

```sh
minisign -Vm catalog.json -P <public key from crates/core/src/catalog.rs>
```

The app performs this check itself before it accepts an online catalog update.

## Reproducing a build

The CLI is built so that an independent rebuild can be compared with the release. Use the matching `404me-<tag>-<target>.buildinfo.txt` from the release:

```sh
git clone https://github.com/DamienDrash/404me && cd 404me
git checkout <tag>                       # commit must equal "commit:" in buildinfo
rustup toolchain install <version>       # rustc version from "rustc -Vv" in buildinfo
rustup target add <target>
export SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)
export RUSTFLAGS="--remap-path-prefix=$PWD=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export CARGO_TARGET_DIR=/tmp/404me-target  # value from "CARGO_TARGET_DIR:" in buildinfo; start empty
cargo +<version> build --release --locked -p four04me-cli --target <target>
sha256sum $CARGO_TARGET_DIR/<target>/release/404me   # compare with the binary inside the release tarball
```

Compare the binary itself (unpack the release tarball), not the tarball. Known limits:

- Same toolchain version and target are required; a different host OS or linker version (e.g. Xcode on macOS, MSVC on Windows) can still change the output. The Linux target is the most practical to reproduce.
- Vendored C code (OpenSSL for SQLCipher, SQLCipher itself) is compiled by the system C compiler – use the same runner image (`runner:` line) and C compiler (`cc:` line) for a bit-for-bit match. The Linux CLI is built on the fixed image `ubuntu-26.04`, so a container of the same Ubuntu release is enough:

  ```sh
  docker run --rm -it --platform linux/amd64 ubuntu:26.04
  apt-get update && apt-get install -y build-essential libdbus-1-dev pkg-config perl git curl
  # then install rustup and follow the steps above
  ```

  Checked on 2026-11-30 (release dry run, commit `d232196`): a rebuild in `ubuntu:26.04` (GCC 15.2.0) from a different checkout path and cargo home was bit-for-bit identical to the CI binary (SHA-256 `166c26a1…acbf8c22a`). The same rebuild in `ubuntu:24.04` (GCC 13.3.0) was not – only the C compiler differed, no build paths were left in the binary.
- The build directory must be the same path (`CARGO_TARGET_DIR`): OpenSSL stores its absolute build path in the binary, which `--remap-path-prefix` does not reach. The checkout itself may live anywhere. Checked on 2026-11-30: two builds from checkouts in different directories differed only in these OpenSSL paths; with the same `CARGO_TARGET_DIR` they were identical.
- Desktop installers (dmg, msi/nsis, AppImage/deb) are **not** bit-for-bit reproducible: they contain bundler timestamps and, when configured, code signatures. Verify them with `SHA256SUMS` and the attestation.
