//! build.zig + build.zig.zon with a (local path) package dependency.
//!
//! `src/main.zig` imports the `mathx` module provided by the dependency, so it
//! can only be compiled through the build system: a bare `zig test src/main.zig`
//! fails. Debugging tests therefore goes through the `install-tests` step below,
//! which the project tasks in `.zed/tasks.json` use.

const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const test_filter = b.option([]const u8, "test-filter", "Only build tests whose name contains this text");

    const mathx = b.dependency("mathx", .{
        .target = target,
        .optimize = optimize,
    }).module("mathx");

    const exe = b.addExecutable(.{
        .name = "stats",
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/main.zig"),
            .target = target,
            .optimize = optimize,
            .imports = &.{
                .{ .name = "mathx", .module = mathx },
            },
        }),
    });
    b.installArtifact(exe);

    const run_cmd = b.addRunArtifact(exe);
    run_cmd.step.dependOn(b.getInstallStep());
    run_cmd.addPassthruArgs();
    const run_step = b.step("run", "Run the app");
    run_step.dependOn(&run_cmd.step);

    const tests = b.addTest(.{
        .name = "stats-tests",
        .root_module = exe.root_module,
        .filters = if (test_filter) |filter| b.dupeStrings(&.{filter}) else &.{},
    });

    const test_step = b.step("test", "Run tests");
    test_step.dependOn(&b.addRunArtifact(tests).step);

    // Installs the test binary instead of running it, so a debugger can launch it.
    const install_tests_step = b.step("install-tests", "Build and install the test binary for debugging");
    install_tests_step.dependOn(&b.addInstallArtifact(tests, .{}).step);
}
