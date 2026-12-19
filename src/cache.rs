//! Local JSON cache management for discovered BLE devices.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use directories::UserDirs;

use crate::models::{CachedDevice, DiscoveredDevice, format_local_iso};

/// Persists discovered BLE devices to a local JSON cache file.
/// Default location: `~/.findphone_cache.json`.
#[derive(Debug, Clone)]
pub struct DeviceCache {
    cache_file: PathBuf,
    devices: HashMap<String, CachedDevice>,
}

impl DeviceCache {
    /// Resolves the default cache path (`~/.findphone_cache.json`).
    pub fn default_cache_path() -> PathBuf {
        if let Some(user_dirs) = UserDirs::new() {
            user_dirs.home_dir().join(".findphone_cache.json")
        } else {
            PathBuf::from(".findphone_cache.json")
        }
    }

    /// Creates a new cache instance and loads existing records if present.
    pub fn new(cache_file: Option<PathBuf>) -> Self {
        let path = cache_file.unwrap_or_else(Self::default_cache_path);
        let mut cache = Self {
            cache_file: path,
            devices: HashMap::new(),
        };
        cache.load();
        cache
    }

    pub fn cache_file(&self) -> &Path {
        &self.cache_file
    }

    /// Loads cached devices from the JSON file. Silently resets to empty on errors.
    pub fn load(&mut self) {
        if !self.cache_file.exists() {
            self.devices.clear();
            return;
        }

        match fs::read_to_string(&self.cache_file) {
            Ok(content) => match serde_json::from_str::<HashMap<String, CachedDevice>>(&content) {
                Ok(data) => self.devices = data,
                Err(_) => self.devices.clear(),
            },
            Err(_) => self.devices.clear(),
        }
    }

    /// Atomically saves current devices to the JSON file.
    pub fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(&self.devices) else {
            return;
        };

        let temp_file = self.cache_file.with_extension("tmp");
        if let Some(parent) = self.cache_file.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = fs::create_dir_all(parent);
        }

        if fs::write(&temp_file, json).is_err() {
            return;
        }

        if fs::rename(&temp_file, &self.cache_file).is_err() {
            // Fallback for filesystems where rename does not overwrite existing files
            let _ = fs::remove_file(&self.cache_file);
            let _ = fs::rename(&temp_file, &self.cache_file);
        }
    }

    /// Updates or inserts a discovered device into cache and persists to disk.
    pub fn update_device(&mut self, device: &DiscoveredDevice) {
        let existing = self.devices.get(&device.address);

        let incoming_name_valid = device
            .name
            .as_deref()
            .is_some_and(|n| !n.trim().is_empty() && n.trim() != "Unknown");

        let name = if incoming_name_valid {
            device.name.clone()
        } else if let Some(prev) = existing
            && prev
                .name
                .as_deref()
                .is_some_and(|n| !n.trim().is_empty() && n.trim() != "Unknown")
        {
            prev.name.clone()
        } else {
            device.name.clone()
        };

        let mut merged_uuids: BTreeSet<String> = device.service_uuids.iter().cloned().collect();
        if let Some(prev) = existing {
            for u in &prev.service_uuids {
                merged_uuids.insert(u.clone());
            }
        }

        let record = CachedDevice {
            address: device.address.clone(),
            name,
            rssi: Some(device.rssi),
            service_uuids: merged_uuids.into_iter().collect(),
            last_seen: device.last_seen,
            last_seen_iso: format_local_iso(device.last_seen),
        };

        self.devices.insert(device.address.clone(), record);
        self.save();
    }

    /// Returns all cached devices sorted by `last_seen` descending.
    pub fn get_all(&self) -> Vec<CachedDevice> {
        let mut list: Vec<CachedDevice> = self.devices.values().cloned().collect();
        list.sort_by(|a, b| b.last_seen.total_cmp(&a.last_seen));
        list
    }

    /// Clears all cached records and removes the cache file from disk.
    pub fn clear(&mut self) {
        self.devices.clear();
        if self.cache_file.exists() {
            let _ = fs::remove_file(&self.cache_file);
        }
    }
}
