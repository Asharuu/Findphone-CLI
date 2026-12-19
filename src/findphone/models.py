"""
Data models and distance tier definitions for Findphone-CLI.
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field
from enum import Enum


class DistanceTier(Enum):
    """
    Distance tiers based on RSSI (dBm) threshold specifications:
    - -45 up   : arm's reach
    - -60      : same table
    - -72      : same room
    - -85      : far, or behind cover
    - below    : very far, or shielded
    """
    ARMS_REACH = ("arm's reach", "bold green", -45)
    SAME_TABLE = ("same table", "green", -60)
    SAME_ROOM = ("same room", "yellow", -72)
    FAR_COVER = ("far, or behind cover", "dark_orange", -85)
    VERY_FAR = ("very far, or shielded", "bold red", float("-inf"))

    def __init__(self, label: str, style: str, threshold: float):
        self.label = label
        self.style = style
        self.threshold = threshold


def get_distance_tier(rssi: float | None) -> DistanceTier:
    """Classifies an RSSI reading into a DistanceTier."""
    if rssi is None:
        return DistanceTier.VERY_FAR
    if rssi >= -45:
        return DistanceTier.ARMS_REACH
    if rssi >= -60:
        return DistanceTier.SAME_TABLE
    if rssi >= -72:
        return DistanceTier.SAME_ROOM
    if rssi >= -85:
        return DistanceTier.FAR_COVER
    return DistanceTier.VERY_FAR


@dataclass
class DiscoveredDevice:
    """Represents a discovered BLE device and its latest advertisement state."""
    address: str
    name: str | None = None
    rssi: int = -100
    service_uuids: list[str] = field(default_factory=list)
    manufacturer_data: dict[int, bytes] = field(default_factory=dict)
    tx_power: int | None = None
    last_seen: float = field(default_factory=time.time)

    @property
    def display_name(self) -> str:
        """Returns the advertised device name or 'Unknown'."""
        if self.name and self.name.strip():
            return self.name.strip()
        return "Unknown"

    def is_stale(self, timeout_seconds: float = 3.5) -> bool:
        """Checks if the device has not sent an advertisement recently."""
        return (time.time() - self.last_seen) > timeout_seconds

    def to_dict(self) -> dict:
        """Converts to JSON-serializable dictionary for caching."""
        return {
            "address": self.address,
            "name": self.name,
            "rssi": self.rssi,
            "service_uuids": self.service_uuids,
            "last_seen": self.last_seen,
            "last_seen_iso": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(self.last_seen)),
        }


@dataclass
class HuntState:
    """State tracking for a targeted BLE hunting session."""
    target_query: str
    target_device: DiscoveredDevice | None = None
    raw_rssi: int | None = None
    smoothed_rssi: float | None = None
    rssi_history: list[int] = field(default_factory=list)
    distance_tier: DistanceTier = DistanceTier.VERY_FAR
    last_seen_time: float = 0.0
    is_stale: bool = True
    sample_count: int = 0

    @property
    def seconds_since_last_seen(self) -> float:
        if self.last_seen_time == 0.0:
            return float("inf")
        return max(0.0, time.time() - self.last_seen_time)
