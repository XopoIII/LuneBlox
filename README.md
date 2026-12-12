<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<div align="center">
  <img src="https://raw.githubusercontent.com/XopoIII/LuneBlox/main/docs/src/assets/logo.png" alt="LuneBlox logo" width="160">

# LuneBlox

**A standalone Luau runtime that runs Luau the way Roblox runs it.**

[![CI](https://img.shields.io/github/actions/workflow/status/XopoIII/LuneBlox/ci.yaml?branch=main&style=flat-square&label=CI)](https://github.com/XopoIII/LuneBlox/actions)
[![License](https://img.shields.io/github/license/XopoIII/LuneBlox?style=flat-square&color=informational)](LICENSE.txt)
[![Release](https://img.shields.io/github/v/release/XopoIII/LuneBlox?style=flat-square&color=informational)](https://github.com/XopoIII/LuneBlox/releases/latest)

[Documentation](https://xopoiii.github.io/LuneBlox/) ·
[Releases](https://github.com/XopoIII/LuneBlox/releases/latest) ·
[Changelog](CHANGELOG.md)

</div>

LuneBlox is [Lune](https://github.com/lune-org/lune) with the [Luau](https://luau-lang.org) underneath
changed, bringing standalone tests and measurements closer to the code players run.

```sh
luneblox run script.luau
luneblox setup              # typedefs for luau-lsp, aliased as @lune
luneblox build script.luau  # a standalone executable, carrying the same Luau and flags
```

## Why LuneBlox

Lune follows the Luau version it ships, with Luau's fast flags left at their defaults. Roblox runs
Luau with its own set of flags: Luau ships new compiler and VM work behind flags that default to off,
and Roblox turns them on remotely. A benchmark or a test run on Lune therefore measures a VM no game
runs.

LuneBlox closes that gap. It follows the Luau version Roblox documents, sets the fast flags the live
Roblox client sets (`crates/lune/src/rt/roblox_fflags.rs`), and builds Luau's C++ at `-O3` instead of
the size profile Lune uses. The exact version is printed in `_VERSION`, and each release records the
move in the changelog.

## Performance

Measured on an Apple M1, median of three runs, on one Luau networking library's generated modules:
interpreted code -- what most Roblox clients run -- is 39 to 57% faster to encode and decode, and
modules that Lune's Luau left interpreted even when natively compiled now compile. Native code is
built with flags matched to the live Roblox client; timings still depend on VM version and host. Roblox
set `DebugCodegenOptSize`, which skips a native optimisation, until client 0.744 turned it off; since
0.11.2 LuneBlox has it off too, and those modules' native fires and decodes run 13 to 38% faster.

`LUNE_ROBLOX_FFLAGS=0` runs with Luau's own defaults instead, to measure what the flags change.

## Where it comes from

LuneBlox is built from [Lune](https://github.com/lune-org/lune) and keeps its whole interface: the same
`@lune/*` libraries, the same task scheduler, the same Roblox datatypes and place/model files. On top
of Lune's globals, every script has Roblox's `Enum`, as a Roblox client has it. The Luau sources and
the build logic for them live in `crates/luau0-src`, so the runtime follows the Luau release the
Roblox client runs without waiting for `mlua`. The documentation covers the command line, every
library and what differs from Lune: <https://xopoiii.github.io/LuneBlox/>.

## Install

With [Rokit](https://github.com/rojo-rbx/rokit):

```sh
rokit add XopoIII/LuneBlox luneblox
```

The command is `luneblox`, so it installs beside an upstream `lune` rather than in its place. Its
typedefs, cross-compilation cache and REPL history live in `~/.luneblox`.

## Contributing

Before a release, compare the fork with upstream Lune:

```sh
git remote add upstream https://github.com/lune-org/lune.git
sh scripts/check-upstream.sh
```

When Roblox moves to a new Luau release:

1. `sh scripts/update-luau.sh 0.750` to replace the sources in `crates/luau0-src`, keep `Custom`, and
   pin the matching package version. Re-apply every fix marked `LuneBlox:` that Luau has not taken.
   `mlua` and `mlua-sys` do not need to move for a Luau release.
2. `luneblox run scripts/generate_roblox_fflags.luau` to regenerate the flag table from Roblox's
   published client settings, limited to the flags that Luau declares.
3. `cargo test --workspace`.

## License

LuneBlox is licensed under the [Mozilla Public License 2.0](LICENSE.txt), as Lune is. It is a
modified version of [Lune](https://github.com/lune-org/lune) by Filip Tibell and Lune's contributors;
the changes are listed in [CHANGELOG.md](CHANGELOG.md).
