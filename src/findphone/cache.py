"""
Local cache management for discovered BLE devices in Findphone-CLI.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

from findphone.models import DiscoveredDevice


class DeviceCache:
    """
    Persists discovered devices to a local JSON cache file.
    Default location: ~/.findphone_cache.json
    """

    def __init__(self, cache_file: Path | str | None = None):
        if cache_file is None:
            home = Path.home()
            self.cache_file = home / ".findphone_cache.json"
        else:
            self.cache_file = Path(cache_file)

        self._devices: dict[str, dict[str, Any]] = {}
        self.load()

    def load(self) -> None:
        """Loads cached devices from the JSON file."""
        if not self.cache_file.exists():
            self._devices = {}
            return

        try:
            with open(self.cache_file, "r", encoding="utf-8") as f:
                data = json.load(f)
                if isinstance(data, dict):
                    self._devices = data
                else:
                    self._devices = {}
        except Exception:
            self._devices = {}

    def save(self) -> None:
        """Saves current devices to the JSON file safely."""
        try:
            temp_file = self.cache_file.with_suffix(".tmp")
            with open(temp_file, "w", encoding="utf-8") as f:
                json.dump(self._devices, f, indent=2, ensure_ascii=False)
            if os.path.exists(self.cache_file):
                os.replace(temp_file, self.cache_file)
            else:
                temp_file.rename(self.cache_file)
        except Exception:
            pass

    def update_device(self, device: DiscoveredDevice) -> None:
        """Updates or adds a device in cache and auto-saves."""
        key = device.address
        existing = self._devices.get(key, {})
        
        # Merge info if previous had a resolved name and current is Unknown
        name = device.name
        if (not name or name == "Unknown") and existing.get("name") and existing.get("name") != "Unknown":
            name = existing.get("name")

        service_uuids = list(set(device.service_uuids + existing.get("service_uuids", [])))

        self._devices[key] = {
            "address": device.address,
            "name": name,
            "rssi": device.rssi,
            "service_uuids": service_uuids,
            "last_seen": device.last_seen,
            "last_seen_iso": device.to_dict()["last_seen_iso"],
        }
        self.save()

    def get_all(self) -> list[dict[str, Any]]:
        """Returns all cached devices sorted by last_seen descending."""
        devices = list(self._devices.values())
        devices.sort(key=lambda d: d.get("last_seen", 0), reverse=True)
        return devices

    def clear(self) -> None:
        """Clears all cached records."""
        self._devices = {}
        if self.cache_file.exists():
            try:
                self.cache_file.unlink()
            except Exception:
                pass
