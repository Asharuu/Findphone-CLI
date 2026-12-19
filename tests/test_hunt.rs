//! Tests for HuntTracker, target matching, and stale timeout detection.

use std::thread;
use std::time::Duration;

use findphone::hunt::HuntTracker;
use findphone::models::{DiscoveredDevice, DistanceTier};

#[test]
fn test_hunt_tracker_matching() {
    let target_uuid = "0000ffff-0000-1000-8000-00805f9b34fb";
    let mut tracker = HuntTracker::new(target_uuid, HuntTracker::DEFAULT_STALE_TIMEOUT);

    let mut dev_match = DiscoveredDevice::new("11:22:33:44:55:66");
    dev_match.name = Some("AndroidPhone".to_string());
    dev_match.rssi = -55;
    dev_match.service_uuids = vec![target_uuid.to_string()];

    let mut dev_nomatch = DiscoveredDevice::new("AA:BB:CC:DD:EE:FF");
    dev_nomatch.name = Some("OtherBeacon".to_string());
    dev_nomatch.rssi = -70;
    dev_nomatch.service_uuids = vec!["0000180d-0000-1000-8000-00805f9b34fb".to_string()];

    assert!(tracker.matches(&dev_match));
    assert!(!tracker.matches(&dev_nomatch));

    // Process match
    let updated = tracker.on_device_advertisement(&dev_match);
    assert!(updated);
    assert_eq!(tracker.state.target_device.as_ref(), Some(&dev_match));
    assert_eq!(tracker.state.raw_rssi, Some(-55));
    assert_eq!(tracker.state.distance_tier, DistanceTier::SameTable);
    assert!(!tracker.state.is_stale);
    assert_eq!(tracker.state.sample_count, 1);
}

#[test]
fn test_hunt_tracker_name_mac_and_short_uuid_matching() {
    let mut dev_pixel = DiscoveredDevice::new("12:34:56:78:9A:BC");
    dev_pixel.name = Some("Google Pixel 8".to_string());
    dev_pixel.rssi = -65;
    dev_pixel.service_uuids = vec!["0000ffff-0000-1000-8000-00805f9b34fb".to_string()];

    let tracker_name = HuntTracker::new("Pixel", HuntTracker::DEFAULT_STALE_TIMEOUT);
    assert!(tracker_name.matches(&dev_pixel));

    let tracker_mac = HuntTracker::new("12:34:56:78:9A:BC", HuntTracker::DEFAULT_STALE_TIMEOUT);
    assert!(tracker_mac.matches(&dev_pixel));

    let tracker_short_uuid = HuntTracker::new("ffff", HuntTracker::DEFAULT_STALE_TIMEOUT);
    assert!(tracker_short_uuid.matches(&dev_pixel));
}

#[test]
fn test_hunt_tracker_stale_detection() {
    let mut tracker = HuntTracker::new("TestTarget", 0.2);
    let mut dev = DiscoveredDevice::new("12:34:56:78:9A:BC");
    dev.name = Some("TestTarget".to_string());
    dev.rssi = -50;

    // Initial state is stale
    assert!(tracker.check_stale());

    // Receive advertisement
    assert!(tracker.on_device_advertisement(&dev));
    assert!(!tracker.check_stale());

    // Wait beyond stale timeout
    thread::sleep(Duration::from_millis(250));
    assert!(tracker.check_stale());
}
