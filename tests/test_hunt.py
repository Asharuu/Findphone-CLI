"""
Tests for HuntTracker, target matching, and stale timeout detection.
"""

import time
from findphone.hunt import HuntTracker
from findphone.models import DiscoveredDevice, DistanceTier


def test_hunt_tracker_matching():
    target_uuid = "0000ffff-0000-1000-8000-00805f9b34fb"
    tracker = HuntTracker(target_query=target_uuid)

    dev_match = DiscoveredDevice(
        address="11:22:33:44:55:66",
        name="AndroidPhone",
        rssi=-55,
        service_uuids=[target_uuid],
    )
    dev_nomatch = DiscoveredDevice(
        address="AA:BB:CC:DD:EE:FF",
        name="OtherBeacon",
        rssi=-70,
        service_uuids=["0000180d-0000-1000-8000-00805f9b34fb"],
    )

    assert tracker.matches(dev_match) is True
    assert tracker.matches(dev_nomatch) is False

    # Process match
    updated = tracker.on_device_advertisement(dev_match)
    assert updated is True
    assert tracker.state.target_device == dev_match
    assert tracker.state.raw_rssi == -55
    assert tracker.state.distance_tier == DistanceTier.SAME_TABLE
    assert tracker.state.is_stale is False
    assert tracker.state.sample_count == 1


def test_hunt_tracker_name_and_mac_matching():
    tracker_name = HuntTracker(target_query="Pixel")
    dev_pixel = DiscoveredDevice(address="12:34:56:78:9A:BC", name="Google Pixel 8", rssi=-65)
    assert tracker_name.matches(dev_pixel) is True

    tracker_mac = HuntTracker(target_query="12:34:56:78:9A:BC")
    assert tracker_mac.matches(dev_pixel) is True


def test_hunt_tracker_stale_detection():
    tracker = HuntTracker(target_query="TestTarget", stale_timeout=0.2)
    dev = DiscoveredDevice(address="12:34:56:78:9A:BC", name="TestTarget", rssi=-50)

    # Initial state is stale
    assert tracker.check_stale() is True

    # Receive advertisement
    tracker.on_device_advertisement(dev)
    assert tracker.check_stale() is False

    # Wait beyond stale timeout
    time.sleep(0.25)
    assert tracker.check_stale() is True
