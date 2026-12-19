//! Terminal display formatting and live TUI rendering for Findphone-CLI.

use std::fmt::Write as FmtWrite;
use std::io::{self, Stdout, Write};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::execute;
use crossterm::style::{Color, Stylize};
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
};

use crate::models::{
    CachedDevice, DiscoveredDevice, DistanceTier, HuntState, get_distance_tier, now_timestamp,
};
use crate::utils::{format_rssi_bar, redact_address, redact_name};

/// RAII guard for flicker-free live terminal rendering on the alternate screen.
pub struct LiveScreen {
    stdout: Stdout,
    active: bool,
}

impl LiveScreen {
    pub fn enter() -> io::Result<Self> {
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide)?;
        Ok(Self {
            stdout,
            active: true,
        })
    }

    /// Redraws the full frame cleanly from the top-left corner without scrolling artifacts.
    pub fn render(&mut self, frame: &str) -> io::Result<()> {
        execute!(self.stdout, MoveTo(0, 0))?;
        for line in frame.lines() {
            self.stdout.write_all(line.as_bytes())?;
            execute!(self.stdout, Clear(ClearType::UntilNewLine))?;
            self.stdout.write_all(b"\r\n")?;
        }
        execute!(self.stdout, Clear(ClearType::FromCursorDown))?;
        self.stdout.flush()
    }

    pub fn leave(&mut self) {
        if self.active {
            let _ = execute!(self.stdout, Show, LeaveAlternateScreen);
            let _ = self.stdout.flush();
            self.active = false;
        }
    }
}

impl Drop for LiveScreen {
    fn drop(&mut self) {
        self.leave();
    }
}

fn style_tier(text: &str, tier: DistanceTier) -> String {
    let styled = text.with(tier.color());
    if tier.is_bold() {
        styled.bold().to_string()
    } else {
        styled.to_string()
    }
}

fn truncate_chars(text: &str, max_width: usize) -> String {
    let count = text.chars().count();
    if count <= max_width {
        return text.to_string();
    }
    if max_width <= 3 {
        return text.chars().take(max_width).collect();
    }
    let mut out: String = text.chars().take(max_width - 3).collect();
    out.push_str("...");
    out
}

fn pad_left(text: &str, width: usize) -> String {
    let truncated = truncate_chars(text, width);
    let len = truncated.chars().count();
    let pad = width.saturating_sub(len);
    format!("{truncated}{}", " ".repeat(pad))
}

fn pad_right(text: &str, width: usize) -> String {
    let truncated = truncate_chars(text, width);
    let len = truncated.chars().count();
    let pad = width.saturating_sub(len);
    format!("{}{truncated}", " ".repeat(pad))
}

fn pad_center(text: &str, width: usize) -> String {
    let truncated = truncate_chars(text, width);
    let len = truncated.chars().count();
    let total_pad = width.saturating_sub(len);
    let left = total_pad / 2;
    let right = total_pad - left;
    format!("{}{truncated}{}", " ".repeat(left), " ".repeat(right))
}

fn format_elapsed(elapsed: f64) -> String {
    if elapsed.is_infinite() {
        "never".to_string()
    } else if elapsed < 1.0 {
        "now".to_string()
    } else if elapsed < 60.0 {
        format!("{elapsed:.1}s ago")
    } else {
        format!("{}m ago", (elapsed / 60.0) as u64)
    }
}

fn table_border(widths: &[usize], left: char, mid: char, right: char, color: Color) -> String {
    let mut line = String::new();
    line.push(left);
    for (idx, &w) in widths.iter().enumerate() {
        if idx > 0 {
            line.push(mid);
        }
        for _ in 0..(w + 2) {
            line.push('─');
        }
    }
    line.push(right);
    line.with(color).to_string()
}

/// Renders the live Survey Mode table of nearby BLE devices sorted by RSSI descending.
pub fn render_survey_table(
    devices: &[DiscoveredDevice],
    redact: bool,
    max_rows: usize,
) -> String {
    let widths = [10, 18, 20, 19, 22, 10, 36];
    let border_color = Color::Blue;
    let vbar = "│".with(border_color).to_string();

    let mut sorted: Vec<&DiscoveredDevice> = devices.iter().collect();
    sorted.sort_by_key(|d| std::cmp::Reverse(d.rssi));
    sorted.truncate(max_rows);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "  {}",
        "BLE Nearby Device Survey".with(Color::Cyan).bold()
    );
    let _ = writeln!(out, "{}", table_border(&widths, '┌', '┬', '┐', border_color));

    let headers = [
        pad_right("RSSI (dBm)", widths[0]),
        pad_left("Signal Meter", widths[1]),
        pad_left("Device Name", widths[2]),
        pad_left("Address / MAC", widths[3]),
        pad_center("Distance Tier", widths[4]),
        pad_right("Last Seen", widths[5]),
        pad_left("Service UUIDs", widths[6]),
    ];

    let _ = write!(out, "{vbar}");
    for header in &headers {
        let _ = write!(out, " {} {vbar}", header.as_str().with(Color::Magenta).bold());
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "{}", table_border(&widths, '├', '┼', '┤', border_color));

    let now = now_timestamp();
    if sorted.is_empty() {
        let total_inner: usize = widths.iter().map(|w| w + 2).sum::<usize>() + widths.len() - 1;
        let msg = pad_center("Scanning for BLE advertisements...", total_inner);
        let _ = writeln!(out, "{vbar}{}{vbar}", msg.dim());
    } else {
        for dev in sorted {
            let tier = get_distance_tier(Some(f64::from(dev.rssi)));
            let bar = format_rssi_bar(Some(f64::from(dev.rssi)), 18);

            let (name_display, addr_display) = if redact {
                (redact_name(dev.name.as_deref()), redact_address(&dev.address))
            } else {
                (dev.display_name().to_string(), dev.address.clone())
            };

            let elapsed = (now - dev.last_seen).max(0.0);
            let seen_str = format_elapsed(elapsed);

            let uuids_str = if dev.service_uuids.is_empty() {
                "-".to_string()
            } else {
                dev.service_uuids.join(", ")
            };

            let rssi_cell = pad_right(&format!("{:+} dBm", dev.rssi), widths[0])
                .with(Color::Cyan)
                .to_string();
            let bar_cell = style_tier(&pad_left(&bar, widths[1]), tier);
            let name_cell = pad_left(&name_display, widths[2])
                .with(Color::White)
                .bold()
                .to_string();
            let addr_cell = pad_left(&addr_display, widths[3]).dim().to_string();
            let tier_cell = style_tier(&pad_center(tier.label(), widths[4]), tier);
            let seen_cell = pad_right(&seen_str, widths[5]).dim().to_string();
            let uuid_cell = pad_left(&uuids_str, widths[6])
                .with(Color::Cyan)
                .dim()
                .to_string();

            let _ = writeln!(
                out,
                "{vbar} {rssi_cell} {vbar} {bar_cell} {vbar} {name_cell} {vbar} {addr_cell} {vbar} {tier_cell} {vbar} {seen_cell} {vbar} {uuid_cell} {vbar}"
            );
        }
    }

    let _ = writeln!(out, "{}", table_border(&widths, '└', '┴', '┘', border_color));
    let _ = writeln!(
        out,
        "  {}",
        format!(
            "Refreshing live • {} device(s) found • Press Ctrl+C to exit",
            devices.len()
        )
        .dim()
    );
    out
}

/// Renders the real-time Hunt Mode status panel for a targeted BLE device.
pub fn render_hunt_panel(state: &HuntState, sound_enabled: bool) -> String {
    let target_name = state
        .target_device
        .as_ref()
        .map(|d| d.display_name().to_string())
        .unwrap_or_else(|| state.target_query.clone());
    let target_addr = state
        .target_device
        .as_ref()
        .map(|d| d.address.as_str())
        .unwrap_or("Scanning...");

    let (status_plain, status_styled, rssi_display, raw_display, tier_plain, tier_styled, bar_plain, bar_styled) =
        match (state.is_stale, state.smoothed_rssi) {
            (false, Some(smoothed)) => {
                let raw = state.raw_rssi.unwrap_or(-100);
                let status_p = "[*] TARGET LOCKED".to_string();
                let tier_p = state.distance_tier.label().to_uppercase();
                let bar_p = format_rssi_bar(Some(smoothed), 32);
                (
                    status_p.clone(),
                    status_p.with(Color::Green).bold().to_string(),
                    format!("{smoothed:.1} dBm"),
                    format!("{raw:+} dBm"),
                    tier_p.clone(),
                    style_tier(&tier_p, state.distance_tier),
                    bar_p.clone(),
                    style_tier(&bar_p, state.distance_tier),
                )
            }
            _ => {
                let status_p = "[!] NO SIGNAL / STALE".to_string();
                let tier_p = "searching / out of range...".to_string();
                let bar_p = format_rssi_bar(None, 32);
                (
                    status_p.clone(),
                    status_p.with(Color::Red).bold().to_string(),
                    "-- dBm".to_string(),
                    "-- dBm".to_string(),
                    tier_p.clone(),
                    tier_p.with(Color::Red).bold().to_string(),
                    bar_p.clone(),
                    bar_p.dim().to_string(),
                )
            }
        };

    let (sound_plain, sound_styled) = if sound_enabled {
        ("ON", "ON".with(Color::Green).bold().to_string())
    } else {
        ("OFF", "OFF".dim().to_string())
    };

    let elapsed = state.seconds_since_last_seen();
    let last_seen_str = if elapsed.is_infinite() {
        "never".to_string()
    } else if elapsed < 60.0 {
        format!("{elapsed:.1}s ago")
    } else {
        format!("{}m ago", (elapsed / 60.0) as u64)
    };

    let history_str = if state.rssi_history.is_empty() {
        "Waiting for packets...".to_string()
    } else {
        let start = state.rssi_history.len().saturating_sub(6);
        state.rssi_history[start..]
            .iter()
            .map(|r| format!("{r:+}"))
            .collect::<Vec<_>>()
            .join(" -> ")
    };

    let border_color = if state.is_stale {
        Color::Red
    } else {
        Color::Green
    };

    let inner_width = 78usize;
    let label_w = 17usize;
    let value_w = inner_width - label_w - 2;

    let vbar = "│".with(border_color).to_string();
    let title = " BLE Device Hunt Mode ";
    let top_dashes = inner_width.saturating_sub(title.chars().count() + 1);
    let top_border = format!(
        "{}{}{}{}",
        "┌─".with(border_color),
        title.with(Color::Green).bold(),
        "─".repeat(top_dashes).with(border_color),
        "┐".with(border_color)
    );
    let bottom_border = format!("└{}┘", "─".repeat(inner_width))
        .with(border_color)
        .to_string();

    let format_row = |label: &str, plain_val: &str, styled_val: &str| -> String {
        let lbl = pad_left(label, label_w).with(Color::White).bold().to_string();
        let vis_len = plain_val.chars().count();
        let pad = value_w.saturating_sub(vis_len);
        format!("{vbar} {lbl}{styled_val}{} {vbar}", " ".repeat(pad))
    };

    let max_name_w = value_w.saturating_sub(target_addr.chars().count() + 3);
    let target_name_fit = truncate_chars(&target_name, max_name_w.max(4));
    let target_plain = format!("{target_name_fit} ({target_addr})");
    let target_styled = format!(
        "{} ({})",
        target_name_fit.as_str().with(Color::Cyan).bold(),
        target_addr.dim()
    );

    let meter_plain = format!("{bar_plain}  {rssi_display}");
    let meter_styled = format!("{bar_styled}  {}", rssi_display.as_str().bold());

    let raw_plain = format!("{raw_display} (instantaneous)");
    let raw_styled = format!("{} (instantaneous)", raw_display.as_str().dim());

    let packet_plain = format!("{last_seen_str} (packets received: {})", state.sample_count);
    let packet_styled = format!(
        "{} (packets received: {})",
        last_seen_str.as_str().dim(),
        state.sample_count
    );

    let footer_plain = "Walk around slowly • Trust smoothed signal trend • Press Ctrl+C to stop";
    let footer_pad = inner_width.saturating_sub(footer_plain.chars().count() + 2);

    let mut out = String::new();
    let _ = writeln!(out, "{top_border}");
    let _ = writeln!(out, "{}", format_row("Target:", &target_plain, &target_styled));
    let _ = writeln!(out, "{}", format_row("Lock Status:", &status_plain, &status_styled));
    let _ = writeln!(out, "{}", format_row("Distance Tier:", &tier_plain, &tier_styled));
    let _ = writeln!(out, "{}", format_row("Signal Meter:", &meter_plain, &meter_styled));
    let _ = writeln!(out, "{}", format_row("Raw RSSI:", &raw_plain, &raw_styled));
    let _ = writeln!(
        out,
        "{}",
        format_row(
            "Recent Trend:",
            &history_str,
            &history_str.as_str().with(Color::Cyan).dim().to_string()
        )
    );
    let _ = writeln!(out, "{}", format_row("Last Packet:", &packet_plain, &packet_styled));
    let _ = writeln!(out, "{}", format_row("Audio Feedback:", sound_plain, &sound_styled));
    let _ = writeln!(out, "{vbar}{}{vbar}", " ".repeat(inner_width));
    let _ = writeln!(
        out,
        "{vbar} {}{} {vbar}",
        footer_plain.dim(),
        " ".repeat(footer_pad)
    );
    let _ = writeln!(out, "{bottom_border}");
    out
}

/// Renders the cached/previously-seen devices table for `--list`.
pub fn render_cache_list_table(devices: &[CachedDevice]) -> String {
    let widths = [4, 20, 20, 10, 22, 19, 36];
    let border_color = Color::Cyan;
    let vbar = "│".with(border_color).to_string();

    let mut out = String::new();
    let _ = writeln!(
        out,
        "  {}",
        "Previously Discovered Devices (Local Cache)"
            .with(Color::Cyan)
            .bold()
    );
    let _ = writeln!(out, "{}", table_border(&widths, '┌', '┬', '┐', border_color));

    let headers = [
        pad_right("#", widths[0]),
        pad_left("Device Name", widths[1]),
        pad_left("Address / MAC", widths[2]),
        pad_right("Last RSSI", widths[3]),
        pad_center("Distance Tier", widths[4]),
        pad_left("Last Seen Time", widths[5]),
        pad_left("Service UUIDs", widths[6]),
    ];

    let _ = write!(out, "{vbar}");
    for header in &headers {
        let _ = write!(out, " {} {vbar}", header.as_str().with(Color::Yellow).bold());
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "{}", table_border(&widths, '├', '┼', '┤', border_color));

    for (idx, dev) in devices.iter().enumerate() {
        let tier = get_distance_tier(dev.rssi.map(f64::from));
        let rssi_str = dev
            .rssi
            .map(|r| format!("{r:+} dBm"))
            .unwrap_or_else(|| "--".to_string());
        let name_str = dev
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unknown");
        let seen_str = if dev.last_seen_iso.is_empty() {
            "Unknown"
        } else {
            &dev.last_seen_iso
        };
        let uuids_str = if dev.service_uuids.is_empty() {
            "-".to_string()
        } else {
            dev.service_uuids.join(", ")
        };

        let idx_cell = pad_right(&(idx + 1).to_string(), widths[0]).dim().to_string();
        let name_cell = pad_left(name_str, widths[1])
            .with(Color::White)
            .bold()
            .to_string();
        let addr_cell = pad_left(&dev.address, widths[2])
            .with(Color::Cyan)
            .dim()
            .to_string();
        let rssi_cell = pad_right(&rssi_str, widths[3])
            .with(Color::Magenta)
            .to_string();
        let tier_cell = style_tier(&pad_center(tier.label(), widths[4]), tier);
        let seen_cell = pad_left(seen_str, widths[5]).dim().to_string();
        let uuid_cell = pad_left(&uuids_str, widths[6]).dim().to_string();

        let _ = writeln!(
            out,
            "{vbar} {idx_cell} {vbar} {name_cell} {vbar} {addr_cell} {vbar} {rssi_cell} {vbar} {tier_cell} {vbar} {seen_cell} {vbar} {uuid_cell} {vbar}"
        );
    }

    let _ = writeln!(out, "{}", table_border(&widths, '└', '┴', '┘', border_color));
    out
}
