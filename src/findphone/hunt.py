"""
Hunt mode logic, RSSI smoothing, distance tier calculation, and stale detection.
"""

from __future__ import annotations

import collections
import time
from typing import Deque

from findphone.models import DiscoveredDevice, DistanceTier, HuntState, get_distance_tier
from findphone.utils import normalize_uuid


class RssiSmoother:
    """
    Computes smoothed RSSI using Exponential Moving Average (EMA)
    combined with a sliding window to dampen shot-to-shot radio fluctuations.
    """

    def __init__(self, alpha: float = 0.35, window_size: int = 8):
        self.alpha = alpha
        self.window_size = window_size
        self._history: Deque[int] = collections.deque(maxlen=window_size)
        self._ema: float | None = None

    def update(self, raw_rssi: int) -> float:
        """Adds a new raw RSSI reading and returns the updated smoothed value."""
        self._history.append(raw_rssi)
        if self._ema is None:
            self._ema = float(raw_rssi)
        else:
            self._ema = (self.alpha * raw_rssi) + ((1.0 - self.alpha) * self._ema)
        return self._ema

    @property
    def value(self) -> float | None:
        """Current smoothed RSSI value."""
        return self._ema

    @property
    def history(self) -> list[int]:
        """Recent raw RSSI values in the window."""
        return list(self._history)

    def reset(self) -> None:
        """Resets the smoother history."""
        self._history.clear()
        self._ema = None


class HuntTracker:
    """Tracks a single target BLE device during hunt mode."""

    def __init__(self, target_query: str, stale_timeout: float = 3.5):
        self.target_query = target_query.strip()
        self.target_query_lower = self.target_query.lower()
        self.stale_timeout = stale_timeout
        self.smoother = RssiSmoother()
        self.state = HuntState(target_query=self.target_query)

    def matches(self, device: DiscoveredDevice) -> bool:
        """
        Checks if a discovered device matches the target query.
        Matches against:
        1. Service UUIDs (128-bit, 32-bit, or 16-bit)
        2. Advertised device name (exact or substring)
        3. MAC / WinRT BLE address
        """
        # Match address
        if device.address.lower() == self.target_query_lower:
            return True

        # Match device name
        if device.name and self.target_query_lower in device.name.lower():
            return True

        # Match Service UUIDs
        for uuid_str in device.service_uuids:
            normalized = normalize_uuid(uuid_str)
            if self.target_query_lower in normalized:
                return True
            # Match 16-bit short UUID if user gave e.g. "ffff" or "0000ffff"
            if len(self.target_query_lower) == 4 and f"0000{self.target_query_lower}-" in normalized:
                return True

        return False

    def on_device_advertisement(self, device: DiscoveredDevice) -> bool:
        """
        Processes an incoming advertisement.
        If it matches the target, updates the hunt state.
        Returns True if this was our target.
        """
        if not self.matches(device):
            return False

        now = time.time()
        smoothed = self.smoother.update(device.rssi)
        tier = get_distance_tier(smoothed)

        self.state.target_device = device
        self.state.raw_rssi = device.rssi
        self.state.smoothed_rssi = smoothed
        self.state.rssi_history = self.smoother.history
        self.state.distance_tier = tier
        self.state.last_seen_time = now
        self.state.is_stale = False
        self.state.sample_count += 1
        return True

    def check_stale(self) -> bool:
        """
        Evaluates whether the target signal has gone stale.
        Returns True if currently stale.
        """
        if self.state.sample_count == 0:
            self.state.is_stale = True
            return True

        elapsed = time.time() - self.state.last_seen_time
        if elapsed > self.stale_timeout:
            self.state.is_stale = True
            return True

        self.state.is_stale = False
        return False
