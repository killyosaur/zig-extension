# Zed Zig

A [Zig](https://ziglang.org/) extension for [Zed](https://zed.dev).

## Debugging

Click the run button beside `main` or a `test` and pick a task under **Debug**. `zig run`,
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
