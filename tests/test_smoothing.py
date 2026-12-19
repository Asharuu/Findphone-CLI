"""
Tests for RSSI smoothing, distance tier classification, and bar meter formatting.
"""

from findphone.hunt import RssiSmoother
from findphone.models import DistanceTier, get_distance_tier
from findphone.utils import format_rssi_bar


def test_distance_tier_classification():
    # Boundary and range tests
    assert get_distance_tier(-40) == DistanceTier.ARMS_REACH
    assert get_distance_tier(-45) == DistanceTier.ARMS_REACH

    assert get_distance_tier(-46) == DistanceTier.SAME_TABLE
    assert get_distance_tier(-60) == DistanceTier.SAME_TABLE

    assert get_distance_tier(-61) == DistanceTier.SAME_ROOM
    assert get_distance_tier(-72) == DistanceTier.SAME_ROOM

    assert get_distance_tier(-73) == DistanceTier.FAR_COVER
    assert get_distance_tier(-85) == DistanceTier.FAR_COVER

    assert get_distance_tier(-86) == DistanceTier.VERY_FAR
    assert get_distance_tier(-105) == DistanceTier.VERY_FAR
    assert get_distance_tier(None) == DistanceTier.VERY_FAR


def test_rssi_smoother_ema():
    smoother = RssiSmoother(alpha=0.5, window_size=5)
    assert smoother.value is None

    # First value sets initial EMA
    val1 = smoother.update(-80)
    assert val1 == -80.0
    assert smoother.value == -80.0

    # Second value: 0.5 * (-60) + 0.5 * (-80) = -70.0
    val2 = smoother.update(-60)
    assert val2 == -70.0
    assert smoother.history == [-80, -60]

    # Third value: 0.5 * (-70) + 0.5 * (-70) = -70.0
    val3 = smoother.update(-70)
    assert val3 == -70.0

    smoother.reset()
    assert smoother.value is None
    assert len(smoother.history) == 0


def test_format_rssi_bar():
    bar_none = format_rssi_bar(None, width=10)
    assert bar_none == "░" * 10

    bar_max = format_rssi_bar(-40, width=10)
    assert bar_max == "█" * 10

    bar_min = format_rssi_bar(-100, width=10)
    assert bar_min == "░" * 10

    bar_mid = format_rssi_bar(-70, width=10)
    # -70 is exactly 50% between -100 and -40
    assert bar_mid == "█████░░░░░"
