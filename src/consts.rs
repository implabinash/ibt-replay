pub const DEFAULT_PORT: u32 = 9000;
pub const DEFAULT_SPEED: f64 = 1.0;

pub const HEADER_SIZE: usize = 112;
pub const CHANNEL_SIZE: usize = 144;

pub const REQ_CHANNELS: [&str; 11] = [
    "SessionTime",
    "Lap",
    "LapDistPct",
    "Speed",
    "Throttle",
    "Brake",
    "SteeringWheelAngle",
    "Gear",
    "RPM",
    "LatAccel",
    "LongAccel",
];
