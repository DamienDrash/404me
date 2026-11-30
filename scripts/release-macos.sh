#!/bin/sh
# Signed and notarized macOS download of 404ME (M5.2).
#
# Builds the universal app from a clean checkout, signs it with a Developer ID Application
# identity (hardened runtime, secure timestamp), notarizes and staples the app, packs it into a
# DMG, signs, notarizes and staples the DMG, then checks Gatekeeper and starts the app.
#
#   scripts/release-macos.sh --check            only the preconditions
#   scripts/release-macos.sh                    build, sign, notarize, staple, check
#   scripts/release-macos.sh --upload vX.Y.Z    additionally add the signed DMG (own name, own
#                                               .sha256) to the draft GitHub release vX.Y.Z
#
# Environment (read at run time, never printed, never stored in the repository):
#   FOUR04ME_SIGN_IDENTITY   name or SHA-1 of a "Developer ID Application" identity in the keychain
#   FOUR04ME_NOTARY_PROFILE  a profile stored with `xcrun notarytool store-credentials`
#   FOUR04ME_RUST            Rust toolchain for the build (default: 1.100.1, as in the release CI)
#   FOUR04ME_ALLOW_DIRTY=1   allow uncommitted changes (test runs only; never for a release)
set -eu

die() { echo "release-macos: $*" >&2; exit 1; }
say() { echo "release-macos: $*"; }

mode=build; tag=
case "${1:-}" in
  --check) mode=check ;;
  --upload) mode=upload; tag=${2:-}; [ -n "$tag" ] || die "--upload needs a tag, e.g. v1.0.0-alpha.1" ;;
  "") ;;
  *) die "unknown option $1 (use --check, --upload <tag> or nothing)" ;;
esac

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
toolchain=${FOUR04ME_RUST:-1.100.1}

# 1. Preconditions.
[ "$(uname -s)" = Darwin ] || die "runs on macOS only"
xcrun --find notarytool >/dev/null 2>&1 || die "xcrun notarytool not found (install Xcode or its command line tools)"
if [ "${FOUR04ME_ALLOW_DIRTY:-}" != 1 ]; then
  [ -z "$(git status --porcelain)" ] || die "the working tree has changes; a release is built from a clean checkout"
fi
[ "$mode" != upload ] || [ "${FOUR04ME_ALLOW_DIRTY:-}" != 1 ] || die "--upload refuses FOUR04ME_ALLOW_DIRTY"

identity=${FOUR04ME_SIGN_IDENTITY:-}
[ -n "$identity" ] || die "FOUR04ME_SIGN_IDENTITY is not set (name or SHA-1 of a Developer ID Application identity)"
kind=$(security find-identity -v -p codesigning | awk -v id="$identity" '
  index($0, id) { sub(/^[^"]*"/, ""); sub(/:.*$/, ""); print; exit }')
case "$kind" in
  "Developer ID Application") ;;
  "") die "no valid signing identity in the keychain matches FOUR04ME_SIGN_IDENTITY" ;;
  *) die "FOUR04ME_SIGN_IDENTITY is a '$kind' identity; a download needs 'Developer ID Application'" ;;
esac
profile=${FOUR04ME_NOTARY_PROFILE:-}
[ -n "$profile" ] || die "FOUR04ME_NOTARY_PROFILE is not set (see docs/RELEASING.md, Signing)"
xcrun notarytool history --keychain-profile "$profile" --output-format json >/dev/null 2>&1 ||
  die "the notary profile in FOUR04ME_NOTARY_PROFILE does not work (xcrun notarytool history failed)"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
commit=$(git rev-parse HEAD)
if [ "$mode" = upload ]; then
  [ "$tag" = "v$version" ] || die "tag $tag does not match the version $version in Cargo.toml"
  git fetch -q --tags --force origin
  remote=$(git ls-remote origin "refs/tags/$tag^{}" | cut -f1)
  [ -n "$remote" ] || remote=$(git ls-remote origin "refs/tags/$tag" | cut -f1)
  [ "$remote" = "$commit" ] || die "HEAD is not the commit of tag $tag on GitHub"
  [ "$(gh release view "$tag" --json isDraft --jq .isDraft 2>/dev/null)" = true ] ||
    die "release $tag does not exist or is no longer a draft; the signed DMG is added before publishing"
fi
say "identity: $kind (from FOUR04ME_SIGN_IDENTITY), notary profile: set, version $version, commit $commit"
[ "$mode" = check ] && { say "preconditions ok"; exit 0; }

# 2. Build the universal app, signed by the Tauri bundler with the hardened runtime.
work=$root/target/release-macos
rm -rf "$work"
mkdir -p "$work"
rustup toolchain install "$toolchain" --profile minimal --target aarch64-apple-darwin --target x86_64-apple-darwin >/dev/null
export RUSTUP_TOOLCHAIN=$toolchain
export SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)
export CARGO_TARGET_DIR=$work/cargo
cargo fetch --locked
(cd app && npm ci --no-audit --no-fund >/dev/null)
say "building (this takes a while)"
(cd app && APPLE_SIGNING_IDENTITY="$identity" npx tauri build --target universal-apple-darwin --bundles app) >"$work/build.log" 2>&1 ||
  { tail -n 30 "$work/build.log" >&2; die "build failed (log: $work/build.log)"; }
git diff --exit-code --quiet -- Cargo.lock || die "the build changed Cargo.lock"
app=$CARGO_TARGET_DIR/universal-apple-darwin/release/bundle/macos/404ME.app
[ -d "$app" ] || die "no app bundle at $app"
codesign --verify --deep --strict "$app" || die "the app's signature does not verify"
codesign -dv "$app" 2>&1 | grep -q 'flags=.*runtime' || die "the app is not signed with the hardened runtime"

# 3. Notarize and staple: first the app, then the DMG that contains it.
notarize() { # notarize <file>
  out=$work/notary-$(basename "$1").json
  xcrun notarytool submit "$1" --keychain-profile "$profile" --wait --output-format json >"$out" 2>/dev/null || true
  st=$(sed -n 's/.*"status" *: *"\([^"]*\)".*/\1/p' "$out" | head -n 1)
  id=$(sed -n 's/.*"id" *: *"\([^"]*\)".*/\1/p' "$out" | head -n 1)
  [ "$st" = Accepted ] || die "notarization of $(basename "$1") ended with '${st:-no answer}'; details: xcrun notarytool log $id --keychain-profile <profile>"
  say "notarized $(basename "$1") (submission $id)"
}
ditto -c -k --keepParent "$app" "$work/404ME.zip"
notarize "$work/404ME.zip"
xcrun stapler staple -q "$app"

dmg=$work/404ME_${version}_universal.dmg
stage=$work/dmg-root
mkdir -p "$stage"
ditto "$app" "$stage/404ME.app"
ln -s /Applications "$stage/Applications"
hdiutil create -quiet -volname 404ME -srcfolder "$stage" -fs HFS+ -format UDZO -ov "$dmg"
codesign --force --timestamp --sign "$identity" "$dmg" 2>"$work/dmg-sign.log" || die "signing the DMG failed"
notarize "$dmg"
xcrun stapler staple -q "$dmg"

# 4. Checks: signatures, Gatekeeper, tickets, and the app from the DMG starts.
xcrun stapler validate -q "$app" || die "no stapled ticket on the app"
xcrun stapler validate -q "$dmg" || die "no stapled ticket on the DMG"
spctl -a -vv -t exec "$app" 2>&1 | grep -q 'source=Notarized Developer ID' || die "Gatekeeper does not accept the app"
spctl -a -vv -t open --context context:primary-signature "$dmg" 2>&1 | grep -q 'source=Notarized Developer ID' ||
  die "Gatekeeper does not accept the DMG"
mnt=$work/mnt
mkdir -p "$mnt"
hdiutil attach -quiet -readonly -nobrowse -mountpoint "$mnt" "$dmg"
codesign --verify --deep --strict "$mnt/404ME.app" || { hdiutil detach -quiet "$mnt"; die "the app inside the DMG does not verify"; }
test_app=$work/started/404ME.app
mkdir -p "$work/started"
ditto "$mnt/404ME.app" "$test_app"
hdiutil detach -quiet "$mnt"
open -n "$test_app"
i=0
until pgrep -f "$test_app/Contents/MacOS/" >/dev/null; do
  i=$((i + 1)); [ $i -gt 30 ] && die "the app from the DMG did not start"
  sleep 1
done
sleep 3
pgrep -f "$test_app/Contents/MacOS/" >/dev/null || die "the app from the DMG quit right after starting"
osascript -e 'tell application id "org.404me.app" to quit' >/dev/null 2>&1 || pkill -f "$test_app/Contents/MacOS/" || true

sum=$(shasum -a 256 "$dmg" | cut -d' ' -f1)
printf '%s  %s\n' "$sum" "$(basename "$dmg")" >"$dmg.sha256"
say "done: $dmg"
say "sha256: $sum"

# 5. Optional: add the signed DMG to the draft release under its own name, with its own
#    checksum file. The CI-built (unsigned) assets, SHA256SUMS and their provenance attestation
#    stay untouched; the signed DMG is built locally and is not covered by that attestation.
if [ "$mode" = upload ]; then
  signed=$work/404ME_${version}_macOS-signed.dmg
  cp "$dmg" "$signed"
  printf '%s  %s\n' "$sum" "$(basename "$signed")" >"$signed.sha256"
  gh release upload "$tag" "$signed" "$signed.sha256"
  say "added $(basename "$signed") and its .sha256 to draft release $tag"
fi
