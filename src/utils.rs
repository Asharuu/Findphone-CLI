//! Utility and helper functions for Findphone-CLI.

fn is_mac_with_sep(address: &str, sep: char) -> bool {
    let mut count = 0usize;
    for part in address.split(sep) {
        if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
            return false;
        }
        count += 1;
    }
    count == 6
}

/// Masks MAC-style addresses for screen recordings or privacy.
///
/// Examples:
/// - `"AA:BB:CC:DD:EE:FF"` -> `"AA:BB:**:**:**:FF"`
/// - `"AA-BB-CC-DD-EE-FF"` -> `"AA-BB-**-**-**-FF"`
/// - WinRT GUID or long identifier -> `"Prefix...Suff"`
pub fn redact_address(address: &str) -> String {
    if address.is_empty() {
        return "Unknown".to_string();
    }

    if is_mac_with_sep(address, ':') {
        let parts: Vec<&str> = address.split(':').collect();
        return format!("{}:{}:**:**:**:{}", parts[0], parts[1], parts[5]);
    }

    if is_mac_with_sep(address, '-') {
        let parts: Vec<&str> = address.split('-').collect();
        return format!("{}-{}-**-**-**-{}", parts[0], parts[1], parts[5]);
    }

    let char_count = address.chars().count();
    if char_count > 12 {
        let prefix: String = address.chars().take(6).collect();
        let suffix: String = address.chars().skip(char_count - 4).collect();
        return format!("{prefix}...{suffix}");
    }

    "**:**:**:**".to_string()
}

/// Redacts unresolved device names or partially masks resolved names.
pub fn redact_name(name: Option<&str>) -> String {
    let Some(raw) = name else {
        return "[Unknown/Masked]".to_string();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unknown") {
        return "[Unknown/Masked]".to_string();
    }

    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 2 {
        return "**".to_string();
    }

    let mut out = String::with_capacity(trimmed.len());
    out.push(chars[0]);
    for _ in 0..(chars.len() - 2) {
        out.push('*');
    }
    out.push(*chars.last().unwrap());
    out
}

/// Normalizes a UUID string to trimmed lowercase format.
pub fn normalize_uuid(uuid_str: &str) -> String {
    uuid_str.trim().to_ascii_lowercase()
}

/// Renders a Unicode progress bar corresponding to RSSI.
/// RSSI range is mapped linearly from `-100 dBm` (0%) to `-40 dBm` (100%).
pub fn format_rssi_bar(rssi: Option<f64>, width: usize) -> String {
    let Some(value) = rssi else {
        return "░".repeat(width);
    };

    const MIN_RSSI: f64 = -100.0;
    const MAX_RSSI: f64 = -40.0;

    let clamped = value.clamp(MIN_RSSI, MAX_RSSI);
    let fraction = (clamped - MIN_RSSI) / (MAX_RSSI - MIN_RSSI);
    let filled = ((fraction * width as f64).round() as usize).min(width);
    let empty = width - filled;

    let mut bar = String::with_capacity(width * 3);
    for _ in 0..filled {
        bar.push('█');
    }
    for _ in 0..empty {
        bar.push('░');
    }
    bar
}
