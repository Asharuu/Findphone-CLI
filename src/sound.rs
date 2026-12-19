//! Windows audio proximity feedback generator for Hunt Mode using Win32 `Beep`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
struct SignalSnapshot {
    rssi: Option<f64>,
    is_stale: bool,
}

/// Computes `(frequency_hz, duration_ms, interval_secs)` for a given smoothed RSSI value.
///
/// - `rssi >= -50.0`: near proximity continuous high-frequency chime (`1750 Hz`, `70 ms`, `0.03 s` pause).
/// - `rssi < -50.0`: clicking cadence scaling linearly over `[-95.0, -50.0]`:
///   - frequency: `850 Hz` -> `1400 Hz`
///   - duration: `35 ms`
///   - interval: `1.20 s` -> `0.12 s`
pub fn compute_beep_params(rssi: f64) -> (u32, u32, f64) {
    if rssi >= -50.0 {
        return (1750, 70, 0.03);
    }

    const MIN_RSSI: f64 = -95.0;
    const MAX_RSSI: f64 = -50.0;

    let clamped = rssi.clamp(MIN_RSSI, MAX_RSSI);
    let ratio = (clamped - MIN_RSSI) / (MAX_RSSI - MIN_RSSI);

    let freq = (850.0 + (ratio * 550.0)) as u32;
    let duration_ms = 35;
    let interval_secs = 1.2 - (ratio * 1.08);
    (freq, duration_ms, interval_secs)
}

#[cfg(windows)]
fn emit_beep(freq_hz: u32, duration_ms: u32) {
    let clamped_freq = freq_hz.clamp(37, 32_767);
    // SAFETY: Win32 `Beep` takes plain integer frequency (Hz) and duration (ms)
    // with no pointers and is safe to call from a dedicated worker thread.
    let ok = unsafe { windows_sys::Win32::System::Diagnostics::Debug::Beep(clamped_freq, duration_ms) };
    if ok == 0 {
        // Fallback when system beep device is unavailable/muted
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(not(windows))]
fn emit_beep(_freq_hz: u32, _duration_ms: u32) {
    use std::io::Write;
    let _ = std::io::stdout().write_all(b"\x07");
    let _ = std::io::stdout().flush();
}

/// Manages non-blocking audio proximity feedback in Hunt Mode.
///
/// Produces a clicking cadence that accelerates as RSSI strengthens,
/// transitioning to a continuous chime past `-50 dBm`, and immediately
/// mutes when the target signal goes stale.
pub struct SoundFeedback {
    running: Arc<AtomicBool>,
    signal: Arc<Mutex<SignalSnapshot>>,
    handle: Option<JoinHandle<()>>,
}

impl Default for SoundFeedback {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundFeedback {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            signal: Arc::new(Mutex::new(SignalSnapshot {
                rssi: None,
                is_stale: true,
            })),
            handle: None,
        }
    }

    /// Starts the background audio feedback worker thread.
    pub fn start(&mut self) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }

        let running = Arc::clone(&self.running);
        let signal = Arc::clone(&self.signal);

        let handle = thread::Builder::new()
            .name("hunt-sound-worker".to_string())
            .spawn(move || {
                while running.load(Ordering::Relaxed) {
                    let snapshot = *signal.lock().unwrap_or_else(|e| e.into_inner());
                    let Some(rssi) = snapshot.rssi else {
                        thread::sleep(Duration::from_millis(50));
                        continue;
                    };
                    if snapshot.is_stale {
                        thread::sleep(Duration::from_millis(50));
                        continue;
                    }

                    let (freq, duration_ms, interval_secs) = compute_beep_params(rssi);
                    emit_beep(freq, duration_ms);

                    if rssi >= -50.0 {
                        thread::sleep(Duration::from_millis(30));
                    } else {
                        // Sleep in 50 ms slices so muting on stale/stop is responsive
                        let steps = ((interval_secs / 0.05) as usize).max(1);
                        for _ in 0..steps {
                            if !running.load(Ordering::Relaxed) {
                                break;
                            }
                            let current = *signal.lock().unwrap_or_else(|e| e.into_inner());
                            if current.is_stale {
                                break;
                            }
                            thread::sleep(Duration::from_millis(50));
                        }
                    }
                }
            })
            .ok();

        self.handle = handle;
    }

    /// Stops the background audio worker thread and mutes immediately.
    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        {
            let mut guard = self.signal.lock().unwrap_or_else(|e| e.into_inner());
            guard.is_stale = true;
            guard.rssi = None;
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }

    /// Updates the current smoothed RSSI reading and stale status.
    pub fn update(&self, rssi: Option<f64>, is_stale: bool) {
        let mut guard = self.signal.lock().unwrap_or_else(|e| e.into_inner());
        guard.rssi = rssi;
        guard.is_stale = is_stale;
    }
}

impl Drop for SoundFeedback {
    fn drop(&mut self) {
        self.stop();
    }
}
