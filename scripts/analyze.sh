#!/usr/bin/env bash

set -euo pipefail

luneblox run scripts/analyze_copy_typedefs

luau-lsp analyze \
	--platform=standard \
	--settings=".vscode/settings.json" \
	--ignore="tests/roblox/rbx-test-files/**" \
	--ignore="crates/luau0-src/luau/**" \
	.lune crates scripts tests
