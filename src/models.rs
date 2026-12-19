//! Data models and distance tier definitions for Findphone-CLI.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, TimeZone};
use crossterm::style::Color;
use serde::{Deserialize, Serialize};

/// Distance tiers based on RSSI (dBm) threshold specifications:
/// - `-45` up : arm's reach
/// - `-60`    : same table
/// - `-72`    : same room
/// - `-85`    : far, or behind cover
/// - below    : very far, or shielded
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DistanceTier {
    ArmsReach,
    SameTable,
    SameRoom,
    FarCover,
    VeryFar,
}

impl DistanceTier {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::ArmsReach => "arm's reach",
            Self::SameTable => "same table",
            Self::SameRoom => "same room",
            Self::FarCover => "far, or behind cover",
            Self::VeryFar => "very far, or shielded",
        }
    }

    pub const fn threshold(&self) -> f64 {
        match self {
            Self::ArmsReach => -45.0,
            Self::SameTable => -60.0,
            Self::SameRoom => -72.0,
            Self::FarCover => -85.0,
            Self::VeryFar => f64::NEG_INFINITY,
        }
    }

    pub const fn color(&self) -> Color {
        match self {
            Self::ArmsReach => Color::Green,
            Self::SameTable => Color::DarkGreen,
            Self::SameRoom => Color::Yellow,
            Self::FarCover => Color::DarkYellow,
            Self::VeryFar => Color::Red,
        }
    }

    pub const fn is_bold(&self) -> bool {
        matches!(self, Self::ArmsReach | Self::VeryFar)
    }
}

/// Classifies an RSSI reading (dBm) into a [`DistanceTier`].
pub fn get_distance_tier(rssi: Option<f64>) -> DistanceTier {
    match rssi {
        None => DistanceTier::VeryFar,
        Some(v) if v >= -45.0 => DistanceTier::ArmsReach,
        Some(v) if v >= -60.0 => DistanceTier::SameTable,
        Some(v) if v >= -72.0 => DistanceTier::SameRoom,
        Some(v) if v >= -85.0 => DistanceTier::FarCover,
        Some(_) => DistanceTier::VeryFar,
    }
}

/// Returns the current Unix epoch timestamp in seconds.
pub fn now_timestamp() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Formats a Unix epoch timestamp into local `"YYYY-MM-DD HH:MM:SS"`.
pub fn format_local_iso(timestamp: f64) -> String {
    let secs = timestamp.trunc() as i64;
    let nanos = ((timestamp.fract().abs()) * 1_000_000_000.0) as u32;
    match Local.timestamp_opt(secs, nanos.min(999_999_999)).single() {
        Some(dt) => dt.format("%Y-%m-%d %H:%M:%S").to_string(),
        None => "Unknown".to_string(),
    }
}

/// Represents a discovered BLE device and its latest advertisement state.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredDevice {
    pub address: String,
    pub name: Option<String>,
    pub rssi: i16,
    pub service_uuids: Vec<String>,
    pub manufacturer_data: HashMap<u16, Vec<u8>>,
    pub tx_power: Option<i16>,
    pub last_seen: f64,
}

impl DiscoveredDevice {
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            name: None,
            rssi: -100,
            service_uuids: Vec::new(),
            manufacturer_data: HashMap::new(),
            tx_power: None,
            last_seen: now_timestamp(),
        }
    }

    /// Returns the advertised device name or `"Unknown"`.
    pub fn display_name(&self) -> &str {
        match self.name.as_deref() {
            Some(n) if !n.trim().is_empty() => n.trim(),
            _ => "Unknown",
        }
    }

    /// Checks if the device has not sent an advertisement recently.
    pub fn is_stale(&self, timeout_seconds: f64) -> bool {
        (now_timestamp() - self.last_seen) > timeout_seconds
    }

    /// Converts to a JSON-serializable record for local caching.
    pub fn to_cached(&self) -> CachedDevice {
        CachedDevice {
            address: self.address.clone(),
            name: self.name.clone(),
            rssi: Some(self.rssi),
            service_uuids: self.service_uuids.clone(),
            last_seen: self.last_seen,
            last_seen_iso: format_local_iso(self.last_seen),
        }
    }
}

/// JSON-serializable device entry stored in `~/.findphone_cache.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CachedDevice {
    pub address: String,
    pub name: Option<String>,
    pub rssi: Option<i16>,
    #[serde(default)]
    pub service_uuids: Vec<String>,
    #[serde(default)]
    pub last_seen: f64,
    #[serde(default)]
    pub last_seen_iso: String,
}

/// State tracking for a targeted BLE hunting session.
#[derive(Debug, Clone)]
pub struct HuntState {
    pub target_query: String,
    pub target_device: Option<DiscoveredDevice>,
    pub raw_rssi: Option<i16>,
    pub smoothed_rssi: Option<f64>,
    pub rssi_history: Vec<i16>,
    pub distance_tier: DistanceTier,
    pub last_seen_time: f64,
    pub is_stale: bool,
    pub sample_count: usize,
}

impl HuntState {
    pub fn new(target_query: impl Into<String>) -> Self {
        Self {
            target_query: target_query.into(),
            target_device: None,
            raw_rssi: None,
            smoothed_rssi: None,
            rssi_history: Vec::new(),
            distance_tier: DistanceTier::VeryFar,
            last_seen_time: 0.0,
            is_stale: true,
            sample_count: 0,
        }
    }

    pub fn seconds_since_last_seen(&self) -> f64 {
        if self.last_seen_time == 0.0 {
            f64::INFINITY
        } else {
            (now_timestamp() - self.last_seen_time).max(0.0)
        }
    }
}
