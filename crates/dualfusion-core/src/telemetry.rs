use crate::{MappedOutput, OutputMode, RawFrame};
use dualfusion_ipc::{OpsLogEntry, PollingStats};

pub const WINDOW: usize = 1024;
/// Inclusive bucket upper bounds in microseconds.
pub const BUCKETS: [u32; 10] = [
    250,
    500,
    1000,
    1500,
    2000,
    3000,
    4000,
    8000,
    16000,
    u32::MAX,
];

#[derive(Debug, Clone, PartialEq)]
pub struct LatencySnapshot {
    pub stats: PollingStats,
    pub jitter_us: f64,
    pub buckets: [u32; BUCKETS.len()],
    pub intervals: usize,
}

pub struct LatencyHistogram {
    last: Option<u64>,
    samples: [u32; WINDOW],
    next: usize,
    count: usize,
}
impl Default for LatencyHistogram {
    fn default() -> Self {
        Self {
            last: None,
            samples: [0; WINDOW],
            next: 0,
            count: 0,
        }
    }
}
impl LatencyHistogram {
    /// O(1) per report. A clock discontinuity simply starts a new interval.
    pub fn record(&mut self, now: u64) {
        if let Some(last) = self.last.replace(now)
            && now > last
        {
            self.samples[self.next] = (now - last).min(u64::from(u32::MAX)) as u32;
            self.next = (self.next + 1) % WINDOW;
            self.count = (self.count + 1).min(WINDOW);
        }
    }

    /// On-demand, exact nearest ranks over the rolling window (not bucket
    /// approximations). Rate is rounded to whole Hz for the IPC contract.
    pub fn snapshot(&self) -> LatencySnapshot {
        let mut sorted = self.samples;
        let s = &mut sorted[..self.count];
        s.sort_unstable();
        let mut buckets = [0; BUCKETS.len()];
        let mut sum = 0u64;
        for &us in s.iter() {
            buckets[BUCKETS.partition_point(|limit| *limit < us)] += 1;
            sum += u64::from(us);
        }
        let n = self.count.max(1) as f64;
        let mean = sum as f64 / n;
        let variance = s
            .iter()
            .map(|&v| (f64::from(v) - mean).powi(2))
            .sum::<f64>()
            / n;
        let rank = |p: usize| {
            s.get((p * self.count).div_ceil(100).saturating_sub(1))
                .copied()
                .unwrap_or(0)
        };
        LatencySnapshot {
            stats: PollingStats {
                hz: if sum == 0 {
                    0
                } else {
                    (1_000_000.0 / mean).round() as u32
                },
                p50_us: rank(50),
                p95_us: rank(95),
                p99_us: rank(99),
                max_us: rank(100),
            },
            jitter_us: variance.sqrt(),
            buckets,
            intervals: self.count,
        }
    }
}

/// Store structured frames, not the two heap-allocated IPC strings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpsFrame {
    pub timestamp_us: u64,
    pub raw_input: RawFrame,
    pub mapped_output: MappedOutput,
}

impl OpsFrame {
    /// Control thread only.
    pub fn to_ipc(&self) -> OpsLogEntry {
        OpsLogEntry {
            timestamp_us: self.timestamp_us,
            raw_input: format!("{:?}", self.raw_input),
            mapped_output: format!("{:?}", self.mapped_output),
        }
    }
}

pub struct OpsLog<const N: usize = 128> {
    frames: [Option<OpsFrame>; N],
    next: usize,
    count: usize,
    pub subscribed: bool,
}
impl<const N: usize> Default for OpsLog<N> {
    fn default() -> Self {
        Self {
            frames: [None; N],
            next: 0,
            count: 0,
            subscribed: false,
        }
    }
}
impl<const N: usize> OpsLog<N> {
    pub fn record(&mut self, frame: OpsFrame, mode: OutputMode, paused: bool) {
        if !self.subscribed || paused || mode == OutputMode::Direct || N == 0 {
            return;
        }
        self.frames[self.next] = Some(frame);
        self.next = (self.next + 1) % N;
        self.count = (self.count + 1).min(N);
    }
    pub fn iter(&self) -> impl Iterator<Item = &OpsFrame> {
        (0..self.count).filter_map(|i| self.frames[(self.next + N - self.count + i) % N].as_ref())
    }
    pub fn pop(&mut self) -> Option<OpsFrame> {
        if self.count == 0 {
            return None;
        }
        let index = (self.next + N - self.count) % N;
        self.count -= 1;
        self.frames[index].take()
    }
}
