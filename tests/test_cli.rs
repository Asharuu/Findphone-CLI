//! Tests for CLI argument parser and flag options.

use clap::Parser;
use findphone::cli::CliArgs;

#[test]
fn test_cli_parser_defaults() {
    let args = CliArgs::try_parse_from(["findphone"]).expect("parse defaults");
    assert!(args.target.is_none());
    assert!(!args.survey);
    assert!(!args.list);
    assert!(!args.sound);
    assert!(!args.redact);
    assert!(args.uuid.is_none());
    assert!((args.stale_timeout - 3.5).abs() < f64::EPSILON);
}

#[test]
fn test_cli_parser_hunt_positional() {
    let args =
        CliArgs::try_parse_from(["findphone", "Pixel_8", "--sound"]).expect("parse hunt args");
    assert_eq!(args.target.as_deref(), Some("Pixel_8"));
    assert_eq!(args.resolved_target(), Some("Pixel_8"));
    assert!(args.sound);
    assert!(!args.redact);
}

#[test]
fn test_cli_parser_survey_redact() {
    let args = CliArgs::try_parse_from(["findphone", "--survey", "--redact"])
        .expect("parse survey redact");
    assert!(args.survey);
    assert!(args.redact);
    assert!(args.target.is_none());
}

#[test]
fn test_cli_parser_list_flag() {
    let args = CliArgs::try_parse_from(["findphone", "--list"]).expect("parse list");
    assert!(args.list);
}

#[test]
fn test_cli_parser_uuid_and_stale_timeout() {
    let args = CliArgs::try_parse_from([
        "findphone",
        "-u",
        "0000ffff-0000-1000-8000-00805f9b34fb",
        "--stale-timeout",
        "5.0",
    ])
    .expect("parse uuid and stale timeout");
    assert_eq!(
        args.resolved_target(),
        Some("0000ffff-0000-1000-8000-00805f9b34fb")
    );
    assert!((args.stale_timeout - 5.0).abs() < f64::EPSILON);
}
