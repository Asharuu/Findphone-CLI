//! Tests for MAC address and device name redaction.

use findphone::utils::{redact_address, redact_name};

#[test]
fn test_redact_address() {
    // Standard colon MAC
    assert_eq!(redact_address("AA:BB:CC:DD:EE:FF"), "AA:BB:**:**:**:FF");

    // Hyphen MAC
    assert_eq!(redact_address("11-22-33-44-55-66"), "11-22-**-**-**-66");

    // WinRT / long GUID address
    let long_addr = "BluetoothDevice_1234567890ABCDEF";
    let redacted = redact_address(long_addr);
    assert!(redacted.contains("..."));
    assert_eq!(redacted, "Blueto...CDEF");

    // Empty
    assert_eq!(redact_address(""), "Unknown");

    // Short non-MAC fallback
    assert_eq!(redact_address("SHORT"), "**:**:**:**");
}

#[test]
fn test_redact_name() {
    // Unknown names
    assert_eq!(redact_name(None), "[Unknown/Masked]");
    assert_eq!(redact_name(Some("Unknown")), "[Unknown/Masked]");
    assert_eq!(redact_name(Some("")), "[Unknown/Masked]");

    // Normal names
    assert_eq!(redact_name(Some("Samsung Galaxy")), "S************y");
    assert_eq!(redact_name(Some("Pixel")), "P***l");
    assert_eq!(redact_name(Some("AB")), "**");
}
