//! Tests for RSSI smoothing, distance tier classification, bar meter formatting, and sound cadence.

use findphone::hunt::RssiSmoother;
use findphone::models::{DistanceTier, get_distance_tier};
use findphone::sound::compute_beep_params;
use findphone::utils::format_rssi_bar;

#[test]
fn test_distance_tier_classification() {
    assert_eq!(get_distance_tier(Some(-40.0)), DistanceTier::ArmsReach);
    assert_eq!(get_distance_tier(Some(-45.0)), DistanceTier::ArmsReach);

    assert_eq!(get_distance_tier(Some(-46.0)), DistanceTier::SameTable);
    assert_eq!(get_distance_tier(Some(-60.0)), DistanceTier::SameTable);

    assert_eq!(get_distance_tier(Some(-61.0)), DistanceTier::SameRoom);
    assert_eq!(get_distance_tier(Some(-72.0)), DistanceTier::SameRoom);

    assert_eq!(get_distance_tier(Some(-73.0)), DistanceTier::FarCover);
    assert_eq!(get_distance_tier(Some(-85.0)), DistanceTier::FarCover);

    assert_eq!(get_distance_tier(Some(-86.0)), DistanceTier::VeryFar);
    assert_eq!(get_distance_tier(Some(-105.0)), DistanceTier::VeryFar);
    assert_eq!(get_distance_tier(None), DistanceTier::VeryFar);
}

#[test]
fn test_rssi_smoother_ema() {
    let mut smoother = RssiSmoother::new(0.5, 5);
    assert!(smoother.value().is_none());

    // First value sets initial EMA
    let val1 = smoother.update(-80);
    assert_eq!(val1, -80.0);
    assert_eq!(smoother.value(), Some(-80.0));

    // Second value: 0.5 * (-60) + 0.5 * (-80) = -70.0
    let val2 = smoother.update(-60);
    assert_eq!(val2, -70.0);
    assert_eq!(smoother.history(), vec![-80, -60]);

    // Third value: 0.5 * (-70) + 0.5 * (-70) = -70.0
    let val3 = smoother.update(-70);
    assert_eq!(val3, -70.0);

    smoother.reset();
    assert!(smoother.value().is_none());
    assert!(smoother.history().is_empty());
}

#[test]
fn test_format_rssi_bar() {
    assert_eq!(format_rssi_bar(None, 10), "░░░░░░░░░░");
    assert_eq!(format_rssi_bar(Some(-40.0), 10), "██████████");
    assert_eq!(format_rssi_bar(Some(-100.0), 10), "░░░░░░░░░░");
    // -70 is exactly 50% between -100 and -40
    assert_eq!(format_rssi_bar(Some(-70.0), 10), "█████░░░░░");
}

#[test]
fn test_compute_beep_params() {
    // Near proximity (-50 dBm and stronger) -> continuous chime
    let (freq_near, dur_near, interval_near) = compute_beep_params(-48.0);
    assert_eq!(freq_near, 1750);
    assert_eq!(dur_near, 70);
    assert!((interval_near - 0.03).abs() < 1e-6);

    // Far edge (-95 dBm) -> lowest frequency, slowest cadence
    let (freq_far, dur_far, interval_far) = compute_beep_params(-95.0);
    assert_eq!(freq_far, 850);
    assert_eq!(dur_far, 35);
    assert!((interval_far - 1.2).abs() < 1e-6);

    // Mid range (-72.5 dBm) -> faster and higher pitch than far edge
    let (freq_mid, dur_mid, interval_mid) = compute_beep_params(-72.5);
    assert!(freq_mid > freq_far && freq_mid < 1400);
    assert_eq!(dur_mid, 35);
    assert!(interval_mid < interval_far && interval_mid > 0.12);
}
