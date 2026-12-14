#!/usr/bin/env bash

set -euo pipefail

luneblox run scripts/analyze_copy_typedefs

# luau-lsp 1.71 made Luau's new type solver the default, and the tree is held
# to it: a file that only the old solver accepts is a file with a typing gap.
luau-lsp analyze \
	--platform=standard \
	--settings=".vscode/settings.json" \
	--ignore="tests/roblox/rbx-test-files/**" \
	--ignore="crates/luau0-src/luau/**" \
	.lune crates scripts tests
