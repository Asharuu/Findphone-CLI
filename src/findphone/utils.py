"""
Utility and helper functions for Findphone-CLI.
"""

from __future__ import annotations

import re


def redact_address(address: str) -> str:
    """
    Masks MAC-style addresses for screen recordings or privacy.
    Examples:
    - "AA:BB:CC:DD:EE:FF" -> "AA:BB:**:**:**:FF"
    - "AA-BB-CC-DD-EE-FF" -> "AA-BB-**-**-**-FF"
    - WinRT GUID or Bluetooth address -> partially masked
    """
    if not address:
        return "Unknown"

    # Colon-separated MAC address (standard 6-byte)
    if re.match(r"^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$", address):
        parts = address.split(":")
        return f"{parts[0]}:{parts[1]}:**:**:**:{parts[5]}"

    # Hyphen-separated MAC address
    if re.match(r"^([0-9A-Fa-f]{2}-){5}[0-9A-Fa-f]{2}$", address):
        parts = address.split("-")
        return f"{parts[0]}-{parts[1]}-**-**-**-{parts[5]}"

    # WinRT / UUID style address
    if len(address) > 12:
        return address[:6] + "..." + address[-4:]

    return "**:**:**:**"


def redact_name(name: str | None, is_unknown_allowed: bool = True) -> str:
    """
    Redacts unresolved device names or masks non-target names if redacted.
    If name is None or 'Unknown', returns '[Redacted/Unknown]' or 'Unknown'.
    """
    if not name or name.strip().lower() == "unknown":
        return "[Unknown/Masked]"
    # Mask partial name to preserve length hint
    trimmed = name.strip()
    if len(trimmed) <= 2:
        return "**"
    return trimmed[0] + ("*" * (len(trimmed) - 2)) + trimmed[-1]


def normalize_uuid(uuid_str: str) -> str:
    """Normalizes UUID string to standard lowercase format without dashes/spaces if needed."""
    return uuid_str.strip().lower()


def format_rssi_bar(rssi: float | None, width: int = 20) -> str:
    """
    Renders an ASCII/Unicode progress bar corresponding to RSSI.
    RSSI range mapped roughly from -100 dBm (0%) to -40 dBm (100%).
    """
    if rssi is None:
        return "░" * width

    min_rssi = -100.0
    max_rssi = -40.0
    clamped = max(min_rssi, min(max_rssi, rssi))
    fraction = (clamped - min_rssi) / (max_rssi - min_rssi)
    filled_blocks = int(round(fraction * width))
    empty_blocks = width - filled_blocks
    return "█" * filled_blocks + "░" * empty_blocks
