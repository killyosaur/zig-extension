//! Single-file example: no build.zig, no build.zig.zon.
//!
//! Debug it from Zed with the runnable on `main` ("zig run") or on any test
//! ("zig test"). Program arguments can be given after `--` in a custom task.

const std = @import("std");

const Point = struct {
    x: i32,
    y: i32,

    fn manhattan(self: Point) u32 {
        return @abs(self.x) + @abs(self.y);
    }
};

fn fib(n: u32) u64 {
    var a: u64 = 0;
    var b: u64 = 1;
    var i: u32 = 0;
    while (i < n) : (i += 1) {
        const next = a + b;
        a = b;
        b = next;
    }
    return a;
}

pub fn main(init: std.process.Init) !void {
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const n: u32 = if (args.len > 1) try std.fmt.parseInt(u32, args[1], 10) else 10;

    const p: Point = .{ .x = 3, .y = -4 };
    const dist = p.manhattan(); // breakpoint: `p`, `n` and `args` are visible here
    const f = fib(n);

    std.debug.print("fib({d}) = {d}, |p| = {d}\n", .{ n, f, dist });
}

test "fib of small numbers" {
    try std.testing.expectEqual(@as(u64, 0), fib(0));
    try std.testing.expectEqual(@as(u64, 1), fib(1));
    try std.testing.expectEqual(@as(u64, 55), fib(10)); // breakpoint
}

test Point {
    const p: Point = .{ .x = -2, .y = 5 };
    try std.testing.expectEqual(@as(u32, 7), p.manhattan());
}
