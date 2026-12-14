#!/usr/bin/env bash

set -euo pipefail

luneblox run scripts/analyze_copy_typedefs

# luau-lsp 1.71 made Luau's new type solver the default. It reports about fifty
# errors in the tests, a mix of real loose typing and solver gaps, so the old
# solver stays pinned until that migration is done on its own.
luau-lsp analyze \
	--platform=standard \
	--settings=".vscode/settings.json" \
	--ignore="tests/roblox/rbx-test-files/**" \
	--ignore="crates/luau0-src/luau/**" \
	--flag:LuauSolverV2=false \
	.lune crates scripts tests
