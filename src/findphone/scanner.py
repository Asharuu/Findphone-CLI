"""
BLE Scanner wrapper using BleakScanner for continuous advertisement monitoring.
"""

from __future__ import annotations

import asyncio
import time
from typing import Callable, Optional

from bleak import BleakScanner
from bleak.backends.device import BLEDevice
from bleak.backends.scanner import AdvertisementData

from findphone.cache import DeviceCache
from findphone.models import DiscoveredDevice


class BleScanner:
    """
    Manages continuous BLE advertisement scanning using Bleak.
    Dispatches incoming advertisements to registered callbacks and updates the local cache.
    """

    def __init__(self, cache: Optional[DeviceCache] = None):
        self.cache = cache or DeviceCache()
        self._devices: dict[str, DiscoveredDevice] = {}
        self._scanner: Optional[BleakScanner] = None
        self._callbacks: list[Callable[[DiscoveredDevice], None]] = []
        self._is_scanning = False

    def add_callback(self, cb: Callable[[DiscoveredDevice], None]) -> None:
        """Registers a listener callback for incoming advertisements."""
        self._callbacks.append(cb)

    @property
    def discovered_devices(self) -> list[DiscoveredDevice]:
        """Returns a list of all currently tracked devices."""
        return list(self._devices.values())

    def _detection_handler(
        self,
        device: BLEDevice,
        advertisement_data: AdvertisementData,
    ) -> None:
        """Internal callback invoked by BleakScanner on each advertisement packet."""
        address = device.address or "Unknown"
        name = advertisement_data.local_name or device.name

        # Service UUIDs
        service_uuids = [str(u).lower() for u in (advertisement_data.service_uuids or [])]

        # Manufacturer data
        mfg_data = advertisement_data.manufacturer_data or {}

        # RSSI
        rssi = advertisement_data.rssi if advertisement_data.rssi is not None else -100

        # TX power
        tx_power = advertisement_data.tx_power

        discovered = DiscoveredDevice(
            address=address,
            name=name,
            rssi=rssi,
            service_uuids=service_uuids,
            manufacturer_data=mfg_data,
            tx_power=tx_power,
            last_seen=time.time(),
        )

        # Update in-memory dict
        self._devices[address] = discovered

        # Update persistent cache
        self.cache.update_device(discovered)

        # Notify callbacks
        for cb in self._callbacks:
            try:
                cb(discovered)
            except Exception:
                pass

    async def start(self) -> None:
        """Starts continuous advertisement scanning."""
        if self._is_scanning:
            return

        self._scanner = BleakScanner(
            detection_callback=self._detection_handler,
        )
        await self._scanner.start()
        self._is_scanning = True

    async def stop(self) -> None:
        """Stops advertisement scanning."""
        if not self._is_scanning or self._scanner is None:
            return

        try:
            await self._scanner.stop()
        except Exception:
            pass
        finally:
            self._is_scanning = False
            self._scanner = None
