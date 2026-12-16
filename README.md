# Zed Zig

A [Zig](https://ziglang.org/) extension for [Zed](https://zed.dev).

## Tasks

| Task | Command | Run button on |
| --- | --- | --- |
| zig run | `zig run <file>` | `main` |
| zig build run | `zig build run` | `main` |
| zig test | `zig test <file> --test-filter <name>` | each `test` |
| zig build _step_ | `zig build <step> --summary all` | each `b.step("<step>", ...)` in `build.zig` |
| zig build test | `zig build test --summary all` | none; task picker only |

`zig build` tasks run from the file's folder, and Zig uses the nearest `build.zig` above it.
**zig build run** and **zig build test** assume the `run` and `test` step names that `zig init`
creates. If your steps have other names, use the run button beside each `b.step(...)` in
`build.zig`, or add your own tasks in `.zed/tasks.json`.

**zig test** uses Zig's `--test-filter`, which keeps every test whose name contains the filter
text. Zig has no exact-match option, so the run button beside `test "parse"` also runs
`test "parse empty input"`.

Zig caches test results: when nothing has changed, `zig build test` doesn't rerun the tests.
The summary marks those steps `cached` instead of printing a fresh count such as `11 pass`.

## Debugging

Click the run button beside `main`, a `test` or a `b.step(...)` and pick a task under **Debug**. `zig run`,
`zig test`, `zig build run` and any `zig build <step>` that installs an executable can be
debugged; program arguments go after `--`. Projects whose tests need the build system (e.g.
they import `build.zig.zon` dependencies) can add a step that installs the test binary. See
[examples/](examples/README.md) for one project of each kind and how they are set up.

## Development

To develop this extension, see the [Developing Extensions](https://zed.dev/docs/extensions/developing-extensions) section of the Zed docs.

**Restart Zed after rebuilding the dev extension.** Rebuilding reloads the extension and stops
ZLS, and Zed does not start it again: hover and other language features stay silent, and
**editor: restart language server** does not bring it back. Closing all Zed windows and
reopening the project does.

The rebuild may also log `working directory grammars\zig not indexed` when this repository is
open in Zed. That comes from Zed noticing the grammar checkout in the ignored `grammars/`
folder and is harmless.
