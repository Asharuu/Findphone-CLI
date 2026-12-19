//! Hunt mode logic, RSSI smoothing, distance tier calculation, and stale detection.

use std::collections::VecDeque;

use crate::models::{DiscoveredDevice, HuntState, get_distance_tier, now_timestamp};
use crate::utils::normalize_uuid;

/// Computes smoothed RSSI using Exponential Moving Average (EMA)
/// combined with a sliding window to dampen shot-to-shot radio fluctuations.
#[derive(Debug, Clone)]
pub struct RssiSmoother {
    alpha: f64,
    window_size: usize,
    history: VecDeque<i16>,
    ema: Option<f64>,
}

impl Default for RssiSmoother {
    fn default() -> Self {
        Self::new(0.35, 8)
    }
}

impl RssiSmoother {
    pub fn new(alpha: f64, window_size: usize) -> Self {
        Self {
            alpha,
            window_size,
            history: VecDeque::with_capacity(window_size),
            ema: None,
        }
    }

    /// Adds a new raw RSSI reading and returns the updated smoothed EMA value.
    pub fn update(&mut self, raw_rssi: i16) -> f64 {
        if self.window_size > 0 {
            if self.history.len() == self.window_size {
                self.history.pop_front();
            }
            self.history.push_back(raw_rssi);
        }

        let updated = match self.ema {
            None => f64::from(raw_rssi),
            Some(prev) => (self.alpha * f64::from(raw_rssi)) + ((1.0 - self.alpha) * prev),
        };
        self.ema = Some(updated);
        updated
    }

    /// Current smoothed RSSI value.
    pub fn value(&self) -> Option<f64> {
        self.ema
    }

    /// Recent raw RSSI values in the sliding window.
    pub fn history(&self) -> Vec<i16> {
        self.history.iter().copied().collect()
    }

    /// Resets the smoother history and EMA state.
    pub fn reset(&mut self) {
        self.history.clear();
        self.ema = None;
    }
}

/// Tracks a single target BLE device during hunt mode.
#[derive(Debug, Clone)]
pub struct HuntTracker {
    pub target_query: String,
    target_query_lower: String,
    pub stale_timeout: f64,
    pub smoother: RssiSmoother,
    pub state: HuntState,
}

impl HuntTracker {
    pub const DEFAULT_STALE_TIMEOUT: f64 = 3.5;

    pub fn new(target_query: impl Into<String>, stale_timeout: f64) -> Self {
        let trimmed = target_query.into().trim().to_string();
        let lower = trimmed.to_lowercase();
        Self {
            state: HuntState::new(trimmed.clone()),
            target_query: trimmed,
            target_query_lower: lower,
            stale_timeout,
            smoother: RssiSmoother::default(),
        }
    }

    /// Checks whether a discovered device matches the target query by:
    /// 1. MAC / BLE address (case-insensitive exact match)
    /// 2. Advertised device name (case-insensitive substring match)
    /// 3. Service UUIDs (128-bit, 32-bit, or 16-bit short UUID match)
    pub fn matches(&self, device: &DiscoveredDevice) -> bool {
        if self.target_query_lower.is_empty() {
            return false;
        }

        // Match address
        if device.address.to_lowercase() == self.target_query_lower {
            return true;
        }

        // Match device name
        if let Some(name) = device.name.as_deref()
            && name.to_lowercase().contains(&self.target_query_lower)
        {
            return true;
        }

        // Match Service UUIDs
        for uuid_str in &device.service_uuids {
            let normalized = normalize_uuid(uuid_str);
            if normalized.contains(&self.target_query_lower) {
                return true;
            }
            if self.target_query_lower.len() == 4
                && normalized.contains(&format!("0000{}-", self.target_query_lower))
            {
                return true;
            }
        }

        false
    }

    /// Processes an incoming advertisement.
    /// If it matches the target, updates the hunt state and returns `true`.
    pub fn on_device_advertisement(&mut self, device: &DiscoveredDevice) -> bool {
        if !self.matches(device) {
            return false;
        }

        let now = now_timestamp();
        let smoothed = self.smoother.update(device.rssi);
        let tier = get_distance_tier(Some(smoothed));

        self.state.target_device = Some(device.clone());
        self.state.raw_rssi = Some(device.rssi);
        self.state.smoothed_rssi = Some(smoothed);
        self.state.rssi_history = self.smoother.history();
        self.state.distance_tier = tier;
        self.state.last_seen_time = now;
        self.state.is_stale = false;
        self.state.sample_count += 1;
        true
    }

    /// Evaluates whether the target signal has gone stale.
    /// Returns `true` if currently stale.
    pub fn check_stale(&mut self) -> bool {
        if self.state.sample_count == 0 {
            self.state.is_stale = true;
            return true;
        }

        let elapsed = now_timestamp() - self.state.last_seen_time;
        if elapsed > self.stale_timeout {
            self.state.is_stale = true;
            return true;
        }

        self.state.is_stale = false;
        false
    }
}
