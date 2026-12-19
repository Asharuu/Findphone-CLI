"""
Windows audio feedback generator for Hunt Mode using winsound.
"""

from __future__ import annotations

import sys
import threading
import time
from typing import Optional

try:
    import winsound
except ImportError:
    winsound = None  # Non-Windows fallback


class SoundFeedback:
    """
    Manages non-blocking audio feedback in Hunt Mode.
    Produces a clicking cadence that accelerates as RSSI strengthens,
    transitioning to a continuous tone past ~ -50 dBm.
    Immediately mutes when the signal goes stale.
    """

    def __init__(self):
        self._running = False
        self._thread: Optional[threading.Thread] = None
        self._current_rssi: Optional[float] = None
        self._is_stale: bool = True
        self._lock = threading.Lock()

    def start(self) -> None:
        """Starts the background audio feedback thread."""
        if self._running:
            return
        self._running = True
        self._thread = threading.Thread(target=self._audio_loop, daemon=True, name="HuntSoundWorker")
        self._thread.start()

    def stop(self) -> None:
        """Stops the background audio thread."""
        self._running = False
        with self._lock:
            self._is_stale = True
            self._current_rssi = None
        if self._thread and self._thread.is_alive():
            self._thread.join(timeout=0.5)

    def update(self, rssi: Optional[float], is_stale: bool) -> None:
        """Updates the current signal readings to adjust sound cadence."""
        with self._lock:
            self._current_rssi = rssi
            self._is_stale = is_stale

    def _audio_loop(self) -> None:
        """Background thread loop that plays beeps at computed cadence."""
        while self._running:
            with self._lock:
                rssi = self._current_rssi
                is_stale = self._is_stale

            if is_stale or rssi is None:
                time.sleep(0.05)
                continue

            try:
                if rssi >= -50.0:
                    # Near proximity: Continuous high-frequency chime
                    freq = 1750
                    duration_ms = 70
                    if winsound:
                        winsound.Beep(freq, duration_ms)
                    else:
                        sys.stdout.write("\a")
                        sys.stdout.flush()
                    time.sleep(0.03)
                else:
                    # Ranged proximity: Cadence clicking that speeds up
                    # Map [-95, -50] -> ratio [0.0, 1.0]
                    min_r = -95.0
                    max_r = -50.0
                    clamped = max(min_r, min(max_r, rssi))
                    ratio = (clamped - min_r) / (max_r - min_r)

                    # Frequency scales from 850Hz to 1400Hz
                    freq = int(850 + (ratio * 550))
                    duration_ms = 35

                    # Interval scales from ~1.2s down to 0.12s
                    interval = 1.2 - (ratio * 1.08)

                    if winsound:
                        winsound.Beep(freq, duration_ms)
                    else:
                        sys.stdout.write("\a")
                        sys.stdout.flush()

                    # Sleep remaining interval in small slices so mute is instant
                    sleep_steps = max(1, int(interval / 0.05))
                    for _ in range(sleep_steps):
                        if not self._running:
                            break
                        with self._lock:
                            if self._is_stale:
                                break
                        time.sleep(0.05)

            except Exception:
                # Silently catch winsound errors (e.g. system sound disabled)
                time.sleep(0.1)
