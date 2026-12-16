# Example projects

Small Zig programs for testing the extension, debugging in particular. Each one has
`// breakpoint` comments on good lines to stop at. They target Zig 0.18-dev (`main` takes a
`std.process.Init`).

Open an example folder on its own (`zed examples/build-zon`), or open the whole repository:
the extension's build tasks run from the current file's folder, so they find the nearest
`build.zig` either way. The `.zed/debug.json` in `build-zon` only works when that folder is
the project root.

To debug: set a breakpoint, click the run button beside `main` or a `test`, and choose a
task under **Debug** (or use `debugger: start` and pick from the list).

| Example | What it covers | Debug with |
| --- | --- | --- |
| `single-file/` | No build system | `zig run` on `main`; `zig test` on any test |
| `build-basic/` | `build.zig` without `build.zig.zon`; the executable (`greeter`) is not named after the folder | `zig build run` on `main`; `zig test` on tests (only relative imports, so plain `zig test` works) |
| `build-zon/` | `build.zig` + `build.zig.zon` with a path dependency (`libs/mathx`) | `zig build run -- 1 2 3 4` on `main` (project task); `zig build install-tests -Dtest-filter` on tests (project task); or the configurations in `.zed/debug.json` |

## How the extension debugs each kind of task

| Task | What runs first | What is debugged |
| --- | --- | --- |
| `zig run <file> [-- args]` | `zig build-exe <file>` into the extension's work folder | that binary, with `args` |
| `zig test <file> --test-filter <name>` | the same command plus `--test-no-exec -femit-bin=…` | the test binary, containing only the matching tests |
| `zig build run [-- args]` | `zig build install --prefix <work folder>` | the executable in `<prefix>/bin`, with `args` |
| `zig build <step> [-- args]` | `zig build <step> --prefix <work folder>` | the executable the step installed |
| `zig build test` | not debuggable: the build runner runs the tests and installs nothing | — |

If a build installs several executables, the one named after the task's folder wins. Otherwise
debug a step that installs just one, or write a `.zed/debug.json` with an explicit `program`.

## Why `build-zon` needs project tasks

`src/main.zig` imports `mathx`, a module that only exists through `build.zig`, so
`zig test src/main.zig` fails with `no module named 'mathx'`. The project adds a
`-Dtest-filter` option and an `install-tests` step that installs the test binary instead of
running it. `.zed/tasks.json` tags both tasks `zig-test`, so they appear on each test's run button.
