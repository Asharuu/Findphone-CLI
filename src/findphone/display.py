"""
Terminal display formatting and rich TUI rendering for Findphone-CLI.
"""

from __future__ import annotations

import time
from typing import Any

from rich.console import Console, Group
from rich.panel import Panel
from rich.table import Table
from rich.text import Text

from findphone.models import DiscoveredDevice, DistanceTier, HuntState, get_distance_tier
from findphone.utils import format_rssi_bar, redact_address, redact_name

console = Console()


def create_survey_table(
    devices: list[DiscoveredDevice],
    redact: bool = False,
    max_rows: int = 15,
) -> Table:
    """Creates a Rich Table displaying nearby BLE devices sorted by RSSI descending."""
    table = Table(
        title="[bold cyan]📡 BLE Nearby Device Survey[/bold cyan]",
        caption=f"[dim]Refreshing live • {len(devices)} device(s) found • Press Ctrl+C to exit[/dim]",
        header_style="bold magenta",
        expand=True,
        border_style="blue",
    )

    table.add_column("RSSI (dBm)", justify="right", style="cyan", width=12)
    table.add_column("Signal Meter", justify="left", width=22)
    table.add_column("Device Name", style="bold white", min_width=18)
    table.add_column("Address / MAC", style="dim", width=20)
    table.add_column("Distance Tier", justify="center", width=22)
    table.add_column("Last Seen", justify="right", style="dim", width=12)
    table.add_column("Service UUIDs", style="dim cyan", overflow="ellipsis")

    # Sort descending by RSSI
    sorted_devices = sorted(devices, key=lambda d: d.rssi, reverse=True)[:max_rows]

    for dev in sorted_devices:
        tier = get_distance_tier(dev.rssi)
        bar = format_rssi_bar(dev.rssi, width=18)

        # Name formatting & redaction
        if redact:
            name_display = redact_name(dev.name)
            addr_display = redact_address(dev.address)
        else:
            name_display = dev.display_name
            addr_display = dev.address

        # Elapsed time
        elapsed = max(0.0, time.time() - dev.last_seen)
        if elapsed < 1.0:
            seen_str = "now"
        elif elapsed < 60:
            seen_str = f"{elapsed:.1f}s ago"
        else:
            seen_str = f"{int(elapsed // 60)}m ago"

        # UUIDs display
        uuids_str = ", ".join(dev.service_uuids) if dev.service_uuids else "-"
        if len(uuids_str) > 36:
            uuids_str = uuids_str[:33] + "..."

        table.add_row(
            f"{dev.rssi:+d} dBm",
            f"[{tier.style}]{bar}[/{tier.style}]",
            name_display,
            addr_display,
            f"[{tier.style}]{tier.label}[/{tier.style}]",
            seen_str,
            uuids_str,
        )

    return table


def create_hunt_panel(state: HuntState, sound_enabled: bool = False) -> Panel:
    """Creates a Rich Panel displaying real-time hunt information for a targeted device."""
    target_name = (
        state.target_device.display_name if state.target_device else state.target_query
    )
    target_addr = state.target_device.address if state.target_device else "Scanning..."

    if state.is_stale or state.smoothed_rssi is None:
        status_text = Text("⚠️ NO SIGNAL / STALE", style="bold red blink")
        rssi_display = "-- dBm"
        raw_display = "-- dBm"
        tier_display = "[bold red]searching / out of range...[/bold red]"
        bar = format_rssi_bar(None, width=32)
        bar_styled = f"[dim]{bar}[/dim]"
    else:
        status_text = Text("🟢 TARGET LOCKED", style="bold green")
        rssi_display = f"{state.smoothed_rssi:.1f} dBm"
        raw_display = f"{state.raw_rssi:+d} dBm"
        tier_display = f"[{state.distance_tier.style}]{state.distance_tier.label.upper()}[/{state.distance_tier.style}]"
        bar = format_rssi_bar(state.smoothed_rssi, width=32)
        bar_styled = f"[{state.distance_tier.style}]{bar}[/{state.distance_tier.style}]"

    sound_str = "[bold green]ON 🔊[/bold green]" if sound_enabled else "[dim]OFF 🔇[/dim]"

    elapsed = state.seconds_since_last_seen
    last_seen_str = "never" if elapsed == float("inf") else (f"{elapsed:.1f}s ago" if elapsed < 60 else f"{int(elapsed // 60)}m ago")

    # History trend line (last 8 samples)
    if state.rssi_history:
        history_str = " → ".join(f"{r:+d}" for r in state.rssi_history[-6:])
    else:
        history_str = "Waiting for packets..."

    content_table = Table.grid(padding=(0, 2))
    content_table.add_column(style="bold white", width=18)
    content_table.add_column()

    content_table.add_row("Target:", f"[bold cyan]{target_name}[/bold cyan] ([dim]{target_addr}[/dim])")
    content_table.add_row("Lock Status:", status_text)
    content_table.add_row("Distance Tier:", tier_display)
    content_table.add_row("Signal Meter:", f"{bar_styled}  [bold]{rssi_display}[/bold]")
    content_table.add_row("Raw RSSI:", f"[dim]{raw_display}[/dim] (instantaneous)")
    content_table.add_row("Recent Trend:", f"[dim cyan]{history_str}[/dim cyan]")
    content_table.add_row("Last Packet:", f"[dim]{last_seen_str}[/dim] (packets received: {state.sample_count})")
    content_table.add_row("Audio Feedback:", sound_str)

    footer = Text.from_markup(
        "\n[dim]Walk around slowly • Trust smoothed signal trend • Press Ctrl+C to stop[/dim]"
    )

    group = Group(content_table, footer)

    panel = Panel(
        group,
        title="[bold green]🎯 BLE Device Hunt Mode[/bold green]",
        border_style="green" if not state.is_stale else "red",
        expand=False,
    )
    return panel


def create_cache_list_table(devices: list[dict[str, Any]]) -> Table:
    """Creates a Rich Table for listing cached/previously-seen devices."""
    table = Table(
        title="[bold cyan]📋 Previously Discovered Devices (Local Cache)[/bold cyan]",
        header_style="bold yellow",
        border_style="cyan",
        expand=True,
    )

    table.add_column("#", justify="right", style="dim", width=4)
    table.add_column("Device Name", style="bold white", min_width=20)
    table.add_column("Address / MAC", style="dim cyan", width=22)
    table.add_column("Last RSSI", justify="right", style="magenta", width=12)
    table.add_column("Distance Tier", justify="center", width=22)
    table.add_column("Last Seen Time", style="dim", width=20)
    table.add_column("Service UUIDs", style="dim", overflow="ellipsis")

    if not devices:
        return table

    for idx, dev in enumerate(devices, start=1):
        rssi = dev.get("rssi")
        tier = get_distance_tier(rssi)
        rssi_str = f"{rssi:+d} dBm" if rssi is not None else "--"
        uuids = dev.get("service_uuids", [])
        uuids_str = ", ".join(uuids) if uuids else "-"

        table.add_row(
            str(idx),
            dev.get("name") or "Unknown",
            dev.get("address", "Unknown"),
            rssi_str,
            f"[{tier.style}]{tier.label}[/{tier.style}]",
            dev.get("last_seen_iso", "Unknown"),
            uuids_str,
        )

    return table
