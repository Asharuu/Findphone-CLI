//! Integration tests for the Findphone-CLI scanning, caching, hunting, and UI pipeline
//! with simulated BLE advertisement events.

use std::sync::{Arc, Mutex};

use findphone::cache::DeviceCache;
use findphone::display::{render_cache_list_table, render_hunt_panel, render_survey_table};
use findphone::hunt::HuntTracker;
use findphone::models::{DiscoveredDevice, DistanceTier};
use findphone::scanner::BleScanner;
use tempfile::tempdir;

#[test]
fn test_survey_mode_pipeline() {
    let dir = tempdir().expect("create temp dir");
    let cache_file = dir.path().join("cache.json");
    let cache = DeviceCache::new(Some(cache_file));
    let scanner = BleScanner::new(cache);

    let mut dev1 = DiscoveredDevice::new("AA:BB:CC:DD:EE:01");
    dev1.name = Some("Device One".to_string());
    dev1.rssi = -52;
    dev1.service_uuids = vec!["0000ffff-0000-1000-8000-00805f9b34fb".to_string()];
    dev1.tx_power = Some(-60);

    let mut dev2 = DiscoveredDevice::new("AA:BB:CC:DD:EE:02");
    dev2.name = None;
    dev2.rssi = -82;

    // Simulate BLE detection handler callbacks
    scanner.handle_detection(dev1);
    scanner.handle_detection(dev2);

    let devices = scanner.discovered_devices();
    assert_eq!(devices.len(), 2);

    // Verify survey table creation (normal)
    let table_normal = render_survey_table(&devices, false, 15);
    assert!(table_normal.contains("Device One"));
    assert!(table_normal.contains("AA:BB:CC:DD:EE:01"));
    assert!(table_normal.contains("2 device(s) found"));

    // Verify survey table creation (redacted)
    let table_redacted = render_survey_table(&devices, true, 15);
    assert!(table_redacted.contains("AA:BB:**:**:**:01"));
    assert!(table_redacted.contains("[Unknown/Masked]"));
    assert!(!table_redacted.contains("AA:BB:CC:DD:EE:01"));

    // Verify cache persistence and cache table rendering
    let cached = scanner.cached_devices();
    assert_eq!(cached.len(), 2);
    let cache_table = render_cache_list_table(&cached);
    assert!(cache_table.contains("Device One"));
}

#[test]
fn test_hunt_mode_pipeline() {
    let dir = tempdir().expect("create temp dir");
    let cache_file = dir.path().join("cache.json");
    let cache = DeviceCache::new(Some(cache_file));
    let scanner = BleScanner::new(cache);

    let tracker = Arc::new(Mutex::new(HuntTracker::new(
        "TargetPhone",
        HuntTracker::DEFAULT_STALE_TIMEOUT,
    )));
    let tracker_cb = Arc::clone(&tracker);
    scanner.add_callback(move |dev| {
        let mut guard = tracker_cb.lock().unwrap();
        guard.on_device_advertisement(dev);
    });

    let mut dev = DiscoveredDevice::new("33:44:55:66:77:88");
    dev.name = Some("TargetPhone".to_string());
    dev.rssi = -42;
    dev.service_uuids = vec!["0000ffff-0000-1000-8000-00805f9b34fb".to_string()];
    dev.tx_power = Some(-50);

    // Trigger advertisement
    scanner.handle_detection(dev);

    let state = {
        let guard = tracker.lock().unwrap();
        assert!(!guard.state.is_stale);
        assert_eq!(guard.state.distance_tier, DistanceTier::ArmsReach);
        assert_eq!(guard.state.raw_rssi, Some(-42));
        assert_eq!(guard.state.smoothed_rssi, Some(-42.0));
        guard.state.clone()
    };

    // Check panel render
    let panel = render_hunt_panel(&state, true);
    assert!(panel.contains("TargetPhone"));
    assert!(panel.contains("TARGET LOCKED"));
    assert!(panel.contains("ARM'S REACH"));
    assert!(panel.contains("ON"));
}
