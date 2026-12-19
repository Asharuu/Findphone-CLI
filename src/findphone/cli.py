"""
Command-line interface (CLI) entrypoint for Findphone-CLI on Windows.
"""

from __future__ import annotations

import argparse
import asyncio
import os
import signal
import sys
import time
from typing import Optional

# Ensure UTF-8 output on Windows consoles to prevent cp1252 charmap encoding errors
if sys.platform == "win32":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if hasattr(sys.stderr, "reconfigure"):
        sys.stderr.reconfigure(encoding="utf-8", errors="replace")

from rich.console import Console
from rich.live import Live
from rich.panel import Panel
from rich.text import Text

from findphone import __version__
from findphone.cache import DeviceCache
from findphone.display import create_cache_list_table, create_hunt_panel, create_survey_table
from findphone.hunt import HuntTracker
from findphone.scanner import BleScanner
from findphone.sound import SoundFeedback

# Default fallback UUID if none provided (configurable via env FINDPHONE_DEFAULT_UUID)
DEFAULT_BEACON_UUID = os.getenv("FINDPHONE_DEFAULT_UUID", "0000ffff-0000-1000-8000-00805f9b34fb")

HELP_EPILOG = """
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
  findphone --list                    # View previously discovered devices from local cache
"""


def build_parser() -> argparse.ArgumentParser:
    """Constructs the argument parser for Findphone-CLI."""
    parser = argparse.ArgumentParser(
        prog="findphone",
        description="Findphone-CLI: Bluetooth Low Energy (BLE) locator & RSSI signal hunter for Windows.",
        epilog=HELP_EPILOG,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )

    parser.add_argument(
        "target",
        nargs="?",
        default=None,
        help="Target Service UUID, Device Name, or MAC address to hunt. If omitted, runs survey mode.",
    )

    parser.add_argument(
        "-s",
        "--survey",
        action="store_true",
        help="Run survey mode to monitor and list all nearby BLE devices (default when no target is specified).",
    )

    parser.add_argument(
        "-l",
        "--list",
        action="store_true",
        help="Display previously-seen devices from local cache (~/.findphone_cache.json) without scanning.",
    )

    parser.add_argument(
        "--sound",
        action="store_true",
        help="Enable audio feedback in hunt mode (speeding click cadence transitioning to continuous tone).",
    )

    parser.add_argument(
        "--redact",
        action="store_true",
        help="Mask MAC addresses and unresolved names in survey mode (useful for screen recordings).",
    )

    parser.add_argument(
        "-u",
        "--uuid",
        type=str,
        default=None,
        help=f"Target Service UUID to hunt (default beacon UUID: {DEFAULT_BEACON_UUID}).",
    )

    parser.add_argument(
        "--stale-timeout",
        type=float,
        default=3.5,
        help="Seconds of silence before marking signal as stale / lost (default: 3.5s).",
    )

    parser.add_argument(
        "-v",
        "--version",
        action="version",
        version=f"%(prog)s {__version__}",
    )

    return parser


async def run_survey_mode(scanner: BleScanner, redact: bool = False) -> None:
    """Executes live in-place survey mode."""
    console = Console()
    console.print("[cyan]Starting BLE Survey scan (Windows WinRT)...[/cyan]\n")

    await scanner.start()

    try:
        with Live(console=console, refresh_per_second=4, screen=False) as live:
            while True:
                devices = scanner.discovered_devices
                table = create_survey_table(devices, redact=redact)
                live.update(table)
                await asyncio.sleep(0.25)
    except asyncio.CancelledError:
        pass
    finally:
        await scanner.stop()
        console.print("\n[dim]Survey scan stopped.[/dim]")


async def run_hunt_mode(
    scanner: BleScanner,
    target: str,
    sound_enabled: bool = False,
    stale_timeout: float = 3.5,
) -> None:
    """Executes live targeted BLE hunting mode."""
    console = Console()
    tracker = HuntTracker(target_query=target, stale_timeout=stale_timeout)
    scanner.add_callback(tracker.on_device_advertisement)

    sound = SoundFeedback()
    if sound_enabled:
        sound.start()

    console.print(f"[bold cyan]Hunting BLE target:[/bold cyan] [bold green]'{target}'[/bold green]")
    if sound_enabled:
        console.print("[dim]Audio feedback enabled (winsound).[/dim]")

    await scanner.start()

    try:
        with Live(console=console, refresh_per_second=6, screen=False) as live:
            while True:
                is_stale = tracker.check_stale()
                panel = create_hunt_panel(tracker.state, sound_enabled=sound_enabled)
                live.update(panel)

                if sound_enabled:
                    sound.update(
                        rssi=tracker.state.smoothed_rssi if not is_stale else None,
                        is_stale=is_stale,
                    )

                await asyncio.sleep(0.15)
    except asyncio.CancelledError:
        pass
    finally:
        if sound_enabled:
            sound.stop()
        await scanner.stop()
        console.print("\n[dim]Hunt session ended.[/dim]")


def main() -> None:
    """Main CLI entrypoint."""
    parser = build_parser()
    args = parser.parse_args()
    console = Console()

    # Mode 1: --list cached devices
    if args.list:
        cache = DeviceCache()
        cached_devices = cache.get_all()
        table = create_cache_list_table(cached_devices)
        console.print(table)
        if not cached_devices:
            console.print("[yellow]No cached devices found yet. Run a survey or hunt scan first.[/yellow]")
        return

    # Determine target
    target = args.target or args.uuid

    cache = DeviceCache()
    scanner = BleScanner(cache=cache)

    loop = asyncio.new_event_loop()
    asyncio.set_event_loop(loop)

    # Mode 2: Hunt mode (if target is specified)
    if target and not args.survey:
        task = loop.create_task(
            run_hunt_mode(
                scanner=scanner,
                target=target,
                sound_enabled=args.sound,
                stale_timeout=args.stale_timeout,
            )
        )
    else:
        # Mode 3: Survey mode (default)
        task = loop.create_task(
            run_survey_mode(
                scanner=scanner,
                redact=args.redact,
            )
        )

    try:
        loop.run_until_complete(task)
    except KeyboardInterrupt:
        task.cancel()
        loop.run_until_complete(asyncio.sleep(0.2))
    except Exception as e:
        console.print(f"[bold red]Bluetooth Error:[/bold red] {e}")
        console.print(
            "[dim]Ensure Bluetooth is turned ON in Windows Settings and this laptop supports BLE central mode.[/dim]"
        )
    finally:
        loop.close()


if __name__ == "__main__":
    main()
