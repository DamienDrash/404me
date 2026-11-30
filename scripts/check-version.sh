#!/usr/bin/env bash
# Checks that every place naming the 404ME version agrees (docs/VERSIONING.md).
# Optional argument: a git tag (e.g. v1.0.0-beta.1) that must match the version.
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0
err() { echo "✗ $*"; fail=1; }

v=$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version = "\(.*\)"/\1/p;}' Cargo.toml)
[ -n "$v" ] || { echo "✗ no workspace version in Cargo.toml"; exit 1; }

# SemVer 2.0.0 and only the pre-release labels the stage model knows.
if ! [[ "$v" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-(alpha|beta|rc)\.[1-9][0-9]*)?$ ]]; then
  err "version $v does not follow docs/VERSIONING.md (x.y.z or x.y.z-alpha|beta|rc.N)"
fi
major=${v%%.*}
if [ "$major" = 0 ] && [[ "$v" == *-* ]]; then
  err "0.y.z is pre-alpha already; pre-release labels start at 1.0.0 ($v)"
fi
case "$v" in
  0.*) stage="pre-alpha" ;;
  *-alpha.*) stage="alpha" ;;
  *-beta.*) stage="beta" ;;
  *-rc.*) stage="release candidate" ;;
  *) stage="stable" ;;
esac

pkg=$(sed -n 's/^  "version": "\(.*\)",$/\1/p' app/package.json | head -1)
[ "$pkg" = "$v" ] || err "app/package.json has $pkg, Cargo.toml has $v"

dep=$(sed -n 's/^four04me-core = { version = "\([^"]*\)".*/\1/p' crates/cli/Cargo.toml)
[ "$dep" = "$v" ] || err "crates/cli/Cargo.toml depends on four04me-core $dep, expected $v"

grep -q '"version"' app/src-tauri/tauri.conf.json && err "tauri.conf.json must not carry its own version"

grep -q "^\*\*Version:\*\* $v (" PO-STATUS.md || err "PO-STATUS.md: line '**Version:** $v (…)' missing"
grep -q "^\*\*Reifegrad:\*\* $stage" PO-STATUS.md || err "PO-STATUS.md: line '**Reifegrad:** $stage' missing"
grep -q "Status: \*\*$stage\*\*" README.md || err "README.md: 'Status: **$stage**' missing"
badge=$(printf '%s' "$stage" | sed -e 's/-/--/g' -e 's/ /%20/g')
grep -qF "badge/stage-$badge-" README.md || err "README.md: stage badge 'badge/stage-$badge-' missing"

if ! grep -q "^## \[$v\]" CHANGELOG.md && ! grep -q '^## \[Unreleased\]' CHANGELOG.md; then
  err "CHANGELOG.md has neither [Unreleased] nor [$v]"
fi

if [ $# -ge 1 ]; then
  tag=${1#refs/tags/}
  [ "$tag" = "v$v" ] || err "tag $tag does not match version v$v"
  grep -q "^## \[$v\]" CHANGELOG.md || err "CHANGELOG.md has no section [$v] for this release"
fi

[ $fail = 0 ] && echo "✓ version $v ($stage) consistent"
exit $fail
