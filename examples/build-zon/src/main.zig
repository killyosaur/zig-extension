const std = @import("std");
const mathx = @import("mathx");

pub fn main(init: std.process.Init) !void {
    const arena = init.arena.allocator();
    const args = try init.minimal.args.toSlice(arena);

    var samples: std.ArrayList(f64) = .empty;
    for (args[1..]) |arg| {
        try samples.append(arena, try std.fmt.parseFloat(f64, arg));
    }
    if (samples.items.len == 0) {
        try samples.appendSlice(arena, &.{ 2, 4, 4, 4, 5, 5, 7, 9 });
    }

    const summary = mathx.summarize(samples.items); // breakpoint
    std.debug.print("n={d} mean={d:.3} stddev={d:.3}\n", .{
        samples.items.len,
        summary.mean,
        summary.stddev,
    });
}

test "summary of the default samples" {
    const summary = mathx.summarize(&.{ 2, 4, 4, 4, 5, 5, 7, 9 });
    try std.testing.expectApproxEqAbs(@as(f64, 5), summary.mean, 1e-9); // breakpoint
    try std.testing.expectApproxEqAbs(@as(f64, 2), summary.stddev, 1e-9);
}

test "summary of a single sample" {
    const summary = mathx.summarize(&.{42});
    try std.testing.expectEqual(@as(f64, 42), summary.mean);
    try std.testing.expectEqual(@as(f64, 0), summary.stddev);
}
