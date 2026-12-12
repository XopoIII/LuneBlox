# luau0-src

LuneBlox's own `luau0-src`: the Luau sources and the build logic that `mlua-sys` calls
from its build script.

The crates.io package of the same name is what normally compiles Luau for `mlua`. LuneBlox
needs to move to a Luau release as soon as the Roblox client does, and the upstream release
cadence is slower than that, so this crate keeps the pin in the repository instead.

## What is here

- `luau/` is Luau, copied from the `luau-lang/luau` release named in `VERSION`. Only the
  components that the runtime compiles are kept: `Ast`, `Bytecode`, `CodeGen`, `Common`,
  `Compiler`, `Config`, `Inliner`, `Require`, `VM`, and `Custom`. `Analysis`, `CLI`, the
  tests, benchmarks, fuzzer, and vendored test-only libraries are not copied.
- `luau/Custom` is from the crates.io `luau0-src` package (MIT). It exposes the fast flag
  setter, the metatable pointer, and the GC dump that `mlua` calls.
- `src/` is the minimal `Build` API that `mlua-sys` uses. It deliberately has no `build.rs`:
  the C++ is compiled from `mlua-sys`'s build script, so the `mlua-sys` profile override in
  the workspace `Cargo.toml` still applies.

## Updating

Run `sh scripts/update-luau.sh <tag>` from the repository root. It copies the new release,
keeps `Custom`, updates `VERSION` and the package version, and runs the gates. The package
version must stay below `0.25.0` while `mlua-sys` asks for `^0.24`, which is why the Luau
release is encoded in the patch component (`0.24.750+luau750`).

## License

The build logic and `Custom` are MIT. Luau is MIT; see `LICENSE`, `luau/LICENSE.txt`, and
`luau/lua_LICENSE.txt`.
