pub const DEFAULT_PORT: u32 = 9000;
pub const DEFAULT_SPEED: f64 = 1.0;

pub const REQ_BUF_SIZE: usize = 39_888;
pub const HEADER_BUF_END: usize = 112;
pub const CHANNEL_BUF_OFFSET: usize = 144;
pub const CHANNEL_SIZE: usize = 144;
pub const SAMPLE_OFFSET: u64 = 50_967;
pub const SAMPLE_SIZE: usize = 1063;

// (buf_start, buf_end)

// Header Block
pub const TICK_RATE_BUF: (usize, usize) = (8, 12);
pub const NUM_CHANNELS_BUF: (usize, usize) = (24, 28);
pub const CHANNEL_OFFSET_BUF: (usize, usize) = (28, 32);
pub const SAMPLE_SIZE_BUF: (usize, usize) = (36, 40);
pub const SAMPLE_OFFSET_BUF: (usize, usize) = (52, 56);

// Channel Block
pub const C_TYPE_BUF: (usize, usize) = (0, 4);
pub const OFFSET_BUF: (usize, usize) = (4, 8);
pub const COUNT_BUF: (usize, usize) = (8, 12);
pub const NAME_BUF: (usize, usize) = (16, 48);
pub const DESC_BUF: (usize, usize) = (48, 112);
pub const UNIT_BUF: (usize, usize) = (112, 144);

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
