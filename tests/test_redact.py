"""
Tests for MAC address and device name redaction.
"""

from findphone.utils import redact_address, redact_name


def test_redact_address():
    # Standard colon MAC
    mac_colon = "AA:BB:CC:DD:EE:FF"
    assert redact_address(mac_colon) == "AA:BB:**:**:**:FF"

    # Hyphen MAC
    mac_hyphen = "11-22-33-44-55-66"
    assert redact_address(mac_hyphen) == "11-22-**-**-**-66"

    # WinRT / long GUID address
    long_addr = "BluetoothDevice_1234567890ABCDEF"
    assert "..." in redact_address(long_addr)

    # Empty
    assert redact_address("") == "Unknown"


def test_redact_name():
    # Unknown names
    assert redact_name(None) == "[Unknown/Masked]"
    assert redact_name("Unknown") == "[Unknown/Masked]"
    assert redact_name("") == "[Unknown/Masked]"

    # Normal names
    assert redact_name("Samsung Galaxy") == "S************y"
    assert redact_name("Pixel") == "P***l"
    assert redact_name("AB") == "**"
