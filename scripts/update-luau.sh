#!/usr/bin/env sh
# Moves the vendored Luau sources to another release.
#
# `crates/luau0-src` keeps the Luau sources and the build logic that `mlua-sys` calls. This replaces
# the ten component directories with a `luau-lang/luau` release, keeps the `Custom` shims that
# `mlua` needs, and pins the matching package version.
#
# The package version must stay below 0.25.0 while mlua-sys asks for ^0.24, so the Luau release is
# carried in the patch component: 0.24.750+luau750. Cargo ignores build metadata when it compares
# versions, which is why the patch changes too.
#
# Usage: update-luau.sh <tag>   (for example: update-luau.sh 0.750)
set -e

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [ "$#" -ne 1 ] || ! printf '%s' "$1" | grep -qE '^0\.[0-9]+$'; then
	echo "update-luau: expected one Luau release, such as 0.750" >&2
	exit 2
fi

TAG="$1"
TAG_NUMBER="${TAG#0.}"
VENDOR="crates/luau0-src"
LUAU="$VENDOR/luau"
MANIFEST="$VENDOR/Cargo.toml"

if [ ! -f "$MANIFEST" ] || [ ! -d "$LUAU/Custom" ]; then
	echo "update-luau: run from the repository root, with $VENDOR in place" >&2
	exit 1
fi
for shim in "$LUAU/Custom/src/lflags.cpp" "$LUAU/Custom/src/lextra.cpp"; do
	if [ ! -f "$shim" ]; then
		echo "update-luau: $shim is missing; mlua needs it" >&2
		exit 1
	fi
done

TMP="$(mktemp -d "${TMPDIR:-/tmp}/luau-update.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT INT TERM

echo "update-luau: downloading Luau $TAG"
curl -fsSL "https://github.com/luau-lang/luau/archive/refs/tags/$TAG.tar.gz" -o "$TMP/luau.tar.gz"
tar -xzf "$TMP/luau.tar.gz" -C "$TMP" --strip-components=1

for component in Ast Bytecode CodeGen Common Compiler Config Inliner Require VM; do
	if [ ! -d "$TMP/$component" ]; then
		echo "update-luau: Luau $TAG has no $component directory" >&2
		exit 1
	fi
	rm -rf "$LUAU/$component"
	cp -R "$TMP/$component" "$LUAU/$component"
done
cp "$TMP/LICENSE.txt" "$TMP/lua_LICENSE.txt" "$LUAU/"

printf '0.%s\n' "$TAG_NUMBER" > "$VENDOR/VERSION"

OLD="$(sed -n 's/^version = "\([^"]*\)"$/\1/p' "$MANIFEST" | head -1)"
NEW="0.24.$TAG_NUMBER+luau$TAG_NUMBER"
export OLD NEW
perl -0pi -e 's/^version = "\Q$ENV{OLD}\E"$/version = "$ENV{NEW}"/m' "$MANIFEST"

# Rewrite the lock entry so `cargo build --locked` sees the new path version.
cargo metadata --format-version 1 >/dev/null
cargo update -p luau0-src >/dev/null

echo "update-luau: Luau $TAG is in $LUAU, package version $NEW"
echo ""
echo "Next:"
echo "  cargo build"
echo "  target/debug/luneblox run scripts/generate_roblox_fflags.luau"
echo "  sh scripts/check-versions.sh"
echo "  cargo nextest run --workspace --all-features"
echo ""
echo "Re-apply any fix marked 'LuneBlox:' that the new release does not have."
