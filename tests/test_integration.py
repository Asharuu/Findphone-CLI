"""
Integration tests for the complete Findphone-CLI scanning and UI pipeline with simulated BLE events.
"""

from unittest.mock import MagicMock
import pytest
from bleak.backends.device import BLEDevice
from bleak.backends.scanner import AdvertisementData

from findphone.cache import DeviceCache
from findphone.display import create_hunt_panel, create_survey_table
from findphone.hunt import HuntTracker
from findphone.models import DistanceTier
from findphone.scanner import BleScanner


def test_survey_mode_pipeline(tmp_path):
    cache_file = tmp_path / "cache.json"
    cache = DeviceCache(cache_file=cache_file)
    scanner = BleScanner(cache=cache)

    # Mock BLE devices
    dev1 = MagicMock(spec=BLEDevice)
    dev1.address = "AA:BB:CC:DD:EE:01"
    dev1.name = "Device One"

    adv1 = MagicMock(spec=AdvertisementData)
    adv1.local_name = "Device One"
    adv1.rssi = -52
    adv1.service_uuids = ["0000ffff-0000-1000-8000-00805f9b34fb"]
    adv1.manufacturer_data = {}
    adv1.tx_power = -60

    dev2 = MagicMock(spec=BLEDevice)
    dev2.address = "AA:BB:CC:DD:EE:02"
    dev2.name = None

    adv2 = MagicMock(spec=AdvertisementData)
    adv2.local_name = None
    adv2.rssi = -82
    adv2.service_uuids = []
    adv2.manufacturer_data = {}
    adv2.tx_power = None

    # Simulate Bleak detection handler callbacks
    scanner._detection_handler(dev1, adv1)
    scanner._detection_handler(dev2, adv2)

    devices = scanner.discovered_devices
    assert len(devices) == 2

    # Verify survey table creation (normal)
    table_normal = create_survey_table(devices, redact=False)
    assert table_normal is not None
    assert len(table_normal.rows) == 2

    # Verify survey table creation (redacted)
    table_redacted = create_survey_table(devices, redact=True)
    assert table_redacted is not None

    # Verify cache persistence
    cached = cache.get_all()
    assert len(cached) == 2


def test_hunt_mode_pipeline(tmp_path):
    cache_file = tmp_path / "cache.json"
    cache = DeviceCache(cache_file=cache_file)
    scanner = BleScanner(cache=cache)

    tracker = HuntTracker(target_query="TargetPhone")
    scanner.add_callback(tracker.on_device_advertisement)

    dev = MagicMock(spec=BLEDevice)
    dev.address = "33:44:55:66:77:88"
    dev.name = "TargetPhone"

    adv = MagicMock(spec=AdvertisementData)
    adv.local_name = "TargetPhone"
    adv.rssi = -42
    adv.service_uuids = ["0000ffff-0000-1000-8000-00805f9b34fb"]
    adv.manufacturer_data = {}
    adv.tx_power = -50

    # Trigger advertisement
    scanner._detection_handler(dev, adv)

    assert tracker.state.is_stale is False
    assert tracker.state.distance_tier == DistanceTier.ARMS_REACH
    assert tracker.state.raw_rssi == -42
    assert tracker.state.smoothed_rssi == -42.0

    # Check panel render
    panel = create_hunt_panel(tracker.state, sound_enabled=True)
    assert panel is not None
