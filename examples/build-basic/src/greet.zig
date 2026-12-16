const std = @import("std");

pub const Mood = enum { calm, excited };

pub fn format(buf: []u8, name: []const u8, mood: Mood) ![]const u8 {
    const punctuation = switch (mood) {
        .calm => ".",
        .excited => "!",
    };
    return std.fmt.bufPrint(buf, "Hello, {s}{s}", .{ name, punctuation });
}

test "excited greeting" {
    var buf: [64]u8 = undefined;
    const message = try format(&buf, "Zig", .excited);
    try std.testing.expectEqualStrings("Hello, Zig!", message);
}
