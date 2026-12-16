const std = @import("std");

pub const Summary = struct {
    mean: f64,
    stddev: f64,
};

/// Mean and population standard deviation. Returns zeros for an empty slice.
pub fn summarize(samples: []const f64) Summary {
    if (samples.len == 0) return .{ .mean = 0, .stddev = 0 };

    var sum: f64 = 0;
    for (samples) |s| sum += s;
    const mean = sum / @as(f64, @floatFromInt(samples.len));

    var sq: f64 = 0;
    for (samples) |s| {
        const d = s - mean;
        sq += d * d;
    }
    const variance = sq / @as(f64, @floatFromInt(samples.len));
    return .{ .mean = mean, .stddev = @sqrt(variance) };
}

test summarize {
    const s = summarize(&.{ 1, 3 });
    try std.testing.expectEqual(@as(f64, 2), s.mean);
    try std.testing.expectEqual(@as(f64, 1), s.stddev);
}
