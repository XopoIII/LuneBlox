#!/usr/bin/env sh
# Show how far LuneBlox and lune-org/lune have moved apart.
#
# Run this before a release, and when deciding whether an upstream fix is worth carrying.
# The comparison uses patch identity (`git cherry`), so a fix adapted under a different commit
# does not show up as missing. Ancestry counts are printed too, because they say how much history
# has accumulated on each side.
#
# The upstream remote is not configured by default:
#
#   git remote add upstream https://github.com/lune-org/lune.git
#
# Usage: check-upstream.sh [<remote>]   (default: upstream)
set -e

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

REMOTE="${1:-upstream}"

if ! git remote get-url "$REMOTE" >/dev/null 2>&1; then
	echo "check-upstream: no '$REMOTE' remote" >&2
	echo "  git remote add $REMOTE https://github.com/lune-org/lune.git" >&2
	exit 1
fi

# Fetch the branch only. Upstream's release tags share names with LuneBlox's own tags (both have
# v0.11.0, for different commits), so `--tags` would be rejected or clobber one of them.
git fetch --quiet "$REMOTE" "+refs/heads/main:refs/remotes/$REMOTE/main"

VERSION="$(sed -n 's/^version = "\([^"]*\)"$/\1/p' crates/lune/Cargo.toml | head -1)"
UPSTREAM_VERSION="$(git show "$REMOTE/main:crates/lune/Cargo.toml" | sed -n 's/^version = "\([^"]*\)"$/\1/p' | head -1)"
BASE="$(git merge-base HEAD "$REMOTE/main")"

printf 'LuneBlox %s against upstream %s\n' "$VERSION" "$UPSTREAM_VERSION"
printf 'Merge base: %s\n\n' "$(git log -1 --format='%h %s' "$BASE")"

FORK_ANCESTRY="$(git rev-list --count --no-merges "$REMOTE/main"..HEAD)"
UPSTREAM_ANCESTRY="$(git rev-list --count --no-merges HEAD.."$REMOTE/main")"
printf 'Fork commits since the merge base: %s\n' "$FORK_ANCESTRY"
printf 'Upstream commits since the merge base: %s\n\n' "$UPSTREAM_ANCESTRY"

FORK_PATCH="$(git cherry "$REMOTE/main" HEAD | awk '$1 == "+" { count++ } END { print count + 0 }')"
UPSTREAM_PATCH="$(git cherry HEAD "$REMOTE/main" | awk '$1 == "+" { count++ } END { print count + 0 }')"

printf 'Fork commits not in upstream by patch identity: %s\n' "$FORK_PATCH"
printf 'Upstream commits not in the fork by patch identity: %s\n\n' "$UPSTREAM_PATCH"

if [ "$UPSTREAM_PATCH" -gt 0 ]; then
	echo "Upstream commits not in the fork:"
	git cherry HEAD "$REMOTE/main" | while read -r sign hash; do
		[ "$sign" = "+" ] || continue
		git log -1 --format='  %h %s' "$hash"
	done
	echo ""
	echo "A fix adapted under a different commit does not appear here; check the changelog and tests"
	echo "before carrying it again."
fi

if [ "$FORK_PATCH" -eq 0 ]; then
	echo "The fork has no commit that upstream does not have."
fi
