# Release process

1. Determine version and stage according to [VERSIONING.md](VERSIONING.md). A stage change (e.g. to `1.0.0-alpha.1`) only when all criteria of that stage are ticked off with evidence in `ROADMAP.md`.
2. Set the version in `Cargo.toml` (`workspace.package.version`), `app/package.json` and the CLI dependency `four04me-core`; update `PO-STATUS.md` (version, stage) and the status line in `README.md`; in `CHANGELOG.md` rename `[Unreleased]` to `[<version>] – <date>`. `tauri.conf.json` carries no version of its own.
3. `scripts/check-version.sh v<version>` must pass.
4. Tag: `git tag v<version> && git push origin v<version>`.
5. The `release.yml` action checks version and tag again and builds:
   - CLI binaries for macOS (arm64, x64), Linux (x64), Windows (x64),
   - desktop installers (dmg, NSIS setup.exe, AppImage/deb) via `tauri-action`,
   - `catalog.json` and – if the secret `CATALOG_MINISIGN_KEY` is set – `catalog.json.minisig`,
   - one `*.buildinfo.txt` per CLI target (toolchain, flags, `SOURCE_DATE_EPOCH`),
   - after all of the above, in the only job with write access: `SHA256SUMS` over every file the build jobs produced, GitHub build-provenance attestations for those files, and the **draft release** with exactly these files.
6. Add the signed macOS download (see *Code signing*): `scripts/release-macos.sh --upload v<version>` on the Mac that holds the Developer ID.
7. Review the draft (every asset listed in `SHA256SUMS`, the signed DMG with its `.sha256`), paste the release notes from `CHANGELOG.md`, publish. Everything before 1.0.0 and every `-alpha`/`-beta`/`-rc` version is marked as a pre-release automatically. If a build job fails, re-run the whole workflow after deleting the tag's draft release – the publishing job only runs when every build succeeded.
8. After publishing: the `MCP bundle` workflow attaches the `.mcpb` and updates the MCP Registry. Then `python3 scripts/packaging/generate.py v<version>` writes the Homebrew, winget and Scoop manifests; commit them – the `Packages` workflow installs each one – and publish them as described in [PACKAGING.md](PACKAGING.md).

## Dry run (no release)

Before the first tag – and whenever the release workflow changes – start it by hand: **Actions → Release → Run workflow** (or `gh workflow run release.yml --ref main`). A dry run builds exactly what a tag would build, with the same reproducibility settings, but publishes nothing: no draft release, no attestation. The installers, CLI tarballs, buildinfo files, `catalog.json` and a `SHA256SUMS` over all of them are attached to the run as artifacts; file names carry `dryrun-<commit>` instead of a tag. The version check runs without a tag. Download the installer for your system from the run, install it and start it once – that is the A3 check without a release.

## Setting up catalog signing (once, maintainers)

Online catalog updates are disabled until a public key is in the code.

1. Create a key pair locally: `minisign -G -p catalog.pub -s catalog.key` (set a password).
2. Store the secret key and password in the password manager and add them as GitHub secrets `CATALOG_MINISIGN_KEY` (content of `catalog.key`) and `CATALOG_MINISIGN_PASSWORD`. **Never commit them.**
3. Put the public key (second line of `catalog.pub`) into `crates/core/src/catalog.rs` at `CATALOG_PUBLIC_KEY` and release.

## Code signing of the desktop app

**macOS: signed and notarized, built locally.** The project's Developer ID stays in the maintainer's keychain and never goes to CI. `scripts/release-macos.sh` builds the universal app from a clean checkout of the tag (Rust 1.100.1 like CI), signs it with the hardened runtime and a secure timestamp, notarizes and staples the app, packs it into a DMG, signs, notarizes and staples the DMG, and checks `codesign --verify --deep --strict`, `spctl` ("Notarized Developer ID") for app and DMG, the stapled tickets, and that the app from the DMG starts. It prints the DMG's SHA-256 and writes a `.sha256` next to it. It never prints the identity or team.

```sh
export FOUR04ME_SIGN_IDENTITY=<SHA-1 or name of the "Developer ID Application" identity>   # security find-identity -v -p codesigning
export FOUR04ME_NOTARY_PROFILE=<profile stored with xcrun notarytool store-credentials>
scripts/release-macos.sh --check            # preconditions only
scripts/release-macos.sh --upload v<version>  # build, sign, notarize, check, add to the draft release
```

`--upload` adds `404ME_<version>_macOS-signed.dmg` and its `.sha256` to the draft release; it refuses unless the tag on GitHub points at HEAD and the release is still a draft. The CI-built unsigned DMG, `SHA256SUMS` and the attestations stay unchanged, because the signed DMG is built outside CI and is not covered by the attestation – its integrity comes from Apple's notarization and its own checksum. Checked on 2026-11-30 (test build of the working tree): both submissions "Accepted", `spctl` "Notarized Developer ID" for app and DMG, the app started.

**Windows: unsigned (decision 2026-11-30).** No paid code-signing certificate. SmartScreen shows "Windows protected your PC" on first start → *More info* → *Run anyway*; the user guide explains this. Verify the installer with `SHA256SUMS` and the attestation.

**Linux:** AppImage and deb are not signed; verify them with `SHA256SUMS` and the attestation.

## Build integrity

`release.yml` hardens every build:

- `cargo build --locked` (CLI, catalog) and `cargo fetch --locked` before the Tauri build, plus a check that the build left `Cargo.lock` untouched – exactly the committed dependency versions are used.
- `SOURCE_DATE_EPOCH` is set to the commit time of the tagged commit.
- `RUSTFLAGS=--remap-path-prefix=<checkout>=/build --remap-path-prefix=<cargo home>=/cargo`, so runner paths do not end up in the binaries.
- CLI tarballs are written deterministically (sorted entries, owner 0, mtime = `SOURCE_DATE_EPOCH`, no gzip timestamp).
- Build jobs only have read access, keep no token in the checkout (`persist-credentials: false`), and hand their output over as workflow artifacts. Every action is pinned to a commit SHA (Dependabot updates the pins).
- The job *Checksums and provenance* is the only one with write access: it collects the artifacts, writes `SHA256SUMS`, creates build-provenance attestations (`actions/attest-build-provenance`) for every file and for `SHA256SUMS`, and creates the draft release with exactly those files.
- Dry runs never sign the catalog (they can start from any branch).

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

Offline, with the signed provenance bundle attached to every release (`404me-<tag>.intoto.jsonl`, from v1.0.0-alpha.1 on). Save the Sigstore trust root once while online; without `--custom-trusted-root` the command still contacts Sigstore:

```sh
gh attestation trusted-root > trusted_root.jsonl      # once, online
gh attestation verify SHA256SUMS --repo DamienDrash/404me --bundle 404me-v1.2.3.intoto.jsonl \
  --signer-workflow DamienDrash/404me/.github/workflows/release.yml \
  --custom-trusted-root trusted_root.jsonl
```

`gh` prints nothing on success when its output is not a terminal; check the exit code or add `--format json`.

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
- Vendored C code (OpenSSL for SQLCipher, SQLCipher itself) is compiled by the system C compiler – use the same runner image (`runner:` line) and C compiler (`cc:` line) for a bit-for-bit match. Releases after v1.0.0-alpha.1 build the Linux CLI on the fixed image `ubuntu-22.04` (the oldest supported one, so the binary needs only glibc 2.35 and runs on Debian 12 and Ubuntu 22.04; v1.0.0-alpha.1 was built on `ubuntu-26.04` and needs glibc 2.39). A container of the same Ubuntu release is enough – the `runner:` line in the buildinfo names the image:

  ```sh
  docker run --rm -it --platform linux/amd64 ubuntu:22.04   # ubuntu:26.04 for v1.0.0-alpha.1
  apt-get update && apt-get install -y build-essential libdbus-1-dev pkg-config perl git curl
  # then install rustup and follow the steps above
  ```

  Not yet checked for `ubuntu-22.04`: the bit-for-bit comparison has to be repeated at the next release dry run (rebuild in `ubuntu:22.04` from a different checkout path and cargo home, compare with the CI binary) and the result recorded here.

  For v1.0.0-alpha.1 (`ubuntu-26.04`), checked on 2026-11-30 (release dry run, commit `d232196`): a rebuild in `ubuntu:26.04` (GCC 15.2.0) from a different checkout path and cargo home was bit-for-bit identical to the CI binary (SHA-256 `166c26a1…acbf8c22a`). The same rebuild in `ubuntu:24.04` (GCC 13.3.0) was not – only the C compiler differed, no build paths were left in the binary.
- The build directory must be the same path (`CARGO_TARGET_DIR`): OpenSSL stores its absolute build path in the binary, which `--remap-path-prefix` does not reach. The checkout itself may live anywhere. Checked on 2026-11-30: two builds from checkouts in different directories differed only in these OpenSSL paths; with the same `CARGO_TARGET_DIR` they were identical.
- Desktop installers (dmg, NSIS setup.exe, AppImage/deb) are **not** bit-for-bit reproducible: they contain bundler timestamps and, when configured, code signatures. Verify them with `SHA256SUMS` and the attestation.
