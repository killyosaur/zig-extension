const std = @import("std");
const greet = @import("greet.zig");

pub fn main(init: std.process.Init) !void {
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const name = if (args.len > 1) args[1] else "world";

    var buf: [64]u8 = undefined;
    const message = try greet.format(&buf, name, .excited); // breakpoint
    std.debug.print("{s}\n", .{message});
}

test {
    _ = greet;
}

test "main formats a calm greeting" {
    var buf: [64]u8 = undefined;
    const message = try greet.format(&buf, "Zed", .calm);
    try std.testing.expectEqualStrings("Hello, Zed.", message); // breakpoint
}
