"""
Tests for local device caching and persistence.
"""

import tempfile
from pathlib import Path

from findphone.cache import DeviceCache
from findphone.models import DiscoveredDevice


def test_device_cache_operations():
    with tempfile.TemporaryDirectory() as tmpdir:
        cache_path = Path(tmpdir) / "test_cache.json"
        cache = DeviceCache(cache_file=cache_path)

        assert len(cache.get_all()) == 0

        dev1 = DiscoveredDevice(
            address="AA:BB:CC:DD:EE:FF",
            name="Phone A",
            rssi=-62,
            service_uuids=["0000ffff-0000-1000-8000-00805f9b34fb"],
        )
        cache.update_device(dev1)

        devices = cache.get_all()
        assert len(devices) == 1
        assert devices[0]["address"] == "AA:BB:CC:DD:EE:FF"
        assert devices[0]["name"] == "Phone A"
        assert devices[0]["rssi"] == -62

        # Create new cache instance from same file to test persistence
        cache2 = DeviceCache(cache_file=cache_path)
        assert len(cache2.get_all()) == 1

        # Clear cache
        cache2.clear()
        assert len(cache2.get_all()) == 0
        assert not cache_path.exists()
