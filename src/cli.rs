//! Command-line interface (CLI) definition and orchestration for Findphone-CLI.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use clap::{ArgAction, Parser};
use crossterm::style::{Color, Stylize};

use crate::cache::DeviceCache;
use crate::display::{LiveScreen, render_cache_list_table, render_hunt_panel, render_survey_table};
use crate::hunt::HuntTracker;
use crate::scanner::BleScanner;
use crate::sound::SoundFeedback;

/// Default fallback beacon Service UUID (overridable via `FINDPHONE_DEFAULT_UUID`).
pub const FALLBACK_BEACON_UUID: &str = "0000ffff-0000-1000-8000-00805f9b34fb";

pub fn default_beacon_uuid() -> String {
    std::env::var("FINDPHONE_DEFAULT_UUID").unwrap_or_else(|_| FALLBACK_BEACON_UUID.to_string())
}

const HELP_EPILOG: &str = "\
KNOWN LIMITATIONS:
  1. No Ringing: Cannot trigger audio on the phone remotely (no cloud/cellular Find My network).
  2. Distance Only (No Bearing): Single Bluetooth radio provides signal strength, not compass bearing/direction.
  3. Indoor Range: ~10-20 meters in open space; significantly attenuated by walls, furniture, pockets, and cases.
  4. Coarse Proxy: BLE RSSI fluctuates naturally; trust the smoothed trend as you walk rather than a single shot.
  5. Beacon App Dependency: Requires the Android companion app to keep BLE beacon broadcasting active.

EXAMPLES:
  findphone                           # Live survey of all nearby BLE devices
  findphone --survey --redact         # Survey mode with masked MAC addresses for recordings
  findphone Pixel_8                   # Hunt phone by advertised device name
  findphone 0000ffff-0000-1000...     # Hunt phone by specific Service UUID
  findphone Pixel_8 --sound           # Hunt with audio geiger-counter cadence feedback
  findphone --list                    # View previously discovered devices from local cache";

/// Command-line arguments for Findphone-CLI.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "findphone",
    version = env!("CARGO_PKG_VERSION"),
    about = "Findphone-CLI: Bluetooth Low Energy (BLE) locator & RSSI signal hunter for Windows.",
    after_help = HELP_EPILOG,
    disable_version_flag = true
)]
pub struct CliArgs {
    /// Target Service UUID, Device Name, or MAC address to hunt. If omitted, runs survey mode.
    pub target: Option<String>,

    /// Run survey mode to monitor and list all nearby BLE devices (default when no target is specified).
    #[arg(short = 's', long = "survey")]
    pub survey: bool,

    /// Display previously-seen devices from local cache (~/.findphone_cache.json) without scanning.
    #[arg(short = 'l', long = "list")]
    pub list: bool,

    /// Enable audio feedback in hunt mode (speeding click cadence transitioning to continuous tone).
    #[arg(long = "sound")]
    pub sound: bool,

    /// Mask MAC addresses and unresolved names in survey mode (useful for screen recordings).
    #[arg(long = "redact")]
    pub redact: bool,

    /// Target Service UUID to hunt (default beacon UUID: 0000ffff-0000-1000-8000-00805f9b34fb).
    #[arg(short = 'u', long = "uuid", value_name = "UUID")]
    pub uuid: Option<String>,

    /// Seconds of silence before marking signal as stale / lost.
    #[arg(long = "stale-timeout", value_name = "SECS", default_value_t = 3.5)]
    pub stale_timeout: f64,

    /// Print version information and exit.
    #[arg(short = 'v', long = "version", action = ArgAction::Version)]
    pub version: Option<bool>,
}

impl CliArgs {
    /// Resolves the hunt target query from positional `target` or `--uuid`.
    pub fn resolved_target(&self) -> Option<&str> {
        self.target.as_deref().or(self.uuid.as_deref())
    }
}

#[cfg(windows)]
fn configure_utf8_console() {
    // SAFETY: SetConsoleOutputCP with CP_UTF8 (65001) is a standard Win32 console call
    // with no pointers and safely enables UTF-8 box-drawing output on Windows terminals.
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleOutputCP(65001);
    }
}

#[cfg(not(windows))]
fn configure_utf8_console() {}

/// Executes live in-place BLE survey mode.
pub async fn run_survey_mode(scanner: &mut BleScanner, redact: bool) -> Result<()> {
    println!(
        "{}\n",
        "Starting BLE Survey scan (Windows WinRT)...".with(Color::Cyan)
    );

    scanner.start().await?;
    let mut screen = LiveScreen::enter()?;
    let mut tick = tokio::time::interval(Duration::from_millis(250));

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                break;
            }
            _ = tick.tick() => {
                let devices = scanner.discovered_devices();
                let frame = render_survey_table(&devices, redact, 15);
                let _ = screen.render(&frame);
            }
        }
    }

    screen.leave();
    scanner.stop().await;
    println!("\n{}", "Survey scan stopped.".dim());
    Ok(())
}

/// Executes live targeted BLE hunt mode.
pub async fn run_hunt_mode(
    scanner: &mut BleScanner,
    target: &str,
    sound_enabled: bool,
    stale_timeout: f64,
) -> Result<()> {
    let tracker = Arc::new(Mutex::new(HuntTracker::new(target, stale_timeout)));
    let tracker_cb = Arc::clone(&tracker);
    scanner.add_callback(move |device| {
        let mut guard = tracker_cb.lock().unwrap_or_else(|e| e.into_inner());
        guard.on_device_advertisement(device);
    });

    let mut sound = SoundFeedback::new();
    if sound_enabled {
        sound.start();
    }

    println!(
        "{} {}",
        "Hunting BLE target:".with(Color::Cyan).bold(),
        format!("'{target}'").with(Color::Green).bold()
    );
    if sound_enabled {
        println!("{}", "Audio feedback enabled (Win32 Beep).".dim());
    }

    if let Err(err) = scanner.start().await {
        if sound_enabled {
            sound.stop();
        }
        return Err(err);
    }

    let mut screen = LiveScreen::enter()?;
    let mut tick = tokio::time::interval(Duration::from_millis(150));

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                break;
            }
            _ = tick.tick() => {
                let (state_snapshot, is_stale) = {
                    let mut guard = tracker.lock().unwrap_or_else(|e| e.into_inner());
                    let stale = guard.check_stale();
                    (guard.state.clone(), stale)
                };

                let frame = render_hunt_panel(&state_snapshot, sound_enabled);
                let _ = screen.render(&frame);

                if sound_enabled {
                    let rssi = if is_stale { None } else { state_snapshot.smoothed_rssi };
                    sound.update(rssi, is_stale);
                }
            }
        }
    }

    screen.leave();
    if sound_enabled {
        sound.stop();
    }
    scanner.stop().await;
    println!("\n{}", "Hunt session ended.".dim());
    Ok(())
}

/// Main CLI entrypoint.
pub async fn run() -> Result<()> {
    configure_utf8_console();
    let args = CliArgs::parse();

    // Mode 1: --list cached devices
    if args.list {
        let cache = DeviceCache::new(None);
        let cached = cache.get_all();
        print!("{}", render_cache_list_table(&cached));
        if cached.is_empty() {
            println!(
                "{}",
                "No cached devices found yet. Run a survey or hunt scan first."
                    .with(Color::Yellow)
            );
        }
        return Ok(());
    }

    let cache = DeviceCache::new(None);
    let mut scanner = BleScanner::new(cache);

    let result = if let Some(target) = args.resolved_target()
        && !args.survey
    {
        run_hunt_mode(&mut scanner, target, args.sound, args.stale_timeout).await
    } else {
        run_survey_mode(&mut scanner, args.redact).await
    };

    if let Err(err) = result {
        eprintln!(
            "{} {err:#}",
            "Bluetooth Error:".with(Color::Red).bold()
        );
        eprintln!(
            "{}",
            "Ensure Bluetooth is turned ON in Windows Settings and this laptop supports BLE central mode."
                .dim()
        );
    }

    Ok(())
}
