//! Tests for local device caching and persistence.

use findphone::cache::DeviceCache;
use findphone::models::DiscoveredDevice;
use tempfile::tempdir;

#[test]
fn test_device_cache_operations() {
    let dir = tempdir().expect("create temp dir");
    let cache_path = dir.path().join("test_cache.json");
    let mut cache = DeviceCache::new(Some(cache_path.clone()));

    assert!(cache.get_all().is_empty());

    let mut dev1 = DiscoveredDevice::new("AA:BB:CC:DD:EE:FF");
    dev1.name = Some("Phone A".to_string());
    dev1.rssi = -62;
    dev1.service_uuids = vec!["0000ffff-0000-1000-8000-00805f9b34fb".to_string()];

    cache.update_device(&dev1);

    let devices = cache.get_all();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].address, "AA:BB:CC:DD:EE:FF");
    assert_eq!(devices[0].name.as_deref(), Some("Phone A"));
    assert_eq!(devices[0].rssi, Some(-62));

    // Reload from same file to verify persistence
    let mut cache2 = DeviceCache::new(Some(cache_path.clone()));
    assert_eq!(cache2.get_all().len(), 1);

    // Updating same device without a name preserves previously resolved name and unions UUIDs
    let mut dev1_update = DiscoveredDevice::new("AA:BB:CC:DD:EE:FF");
    dev1_update.name = None;
    dev1_update.rssi = -54;
    dev1_update.service_uuids = vec!["0000180d-0000-1000-8000-00805f9b34fb".to_string()];
    cache2.update_device(&dev1_update);

    let updated = cache2.get_all();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0].name.as_deref(), Some("Phone A"));
    assert_eq!(updated[0].rssi, Some(-54));
    assert_eq!(updated[0].service_uuids.len(), 2);

    // Clear cache
    cache2.clear();
    assert!(cache2.get_all().is_empty());
    assert!(!cache_path.exists());
}
