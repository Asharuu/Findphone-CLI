"""
Tests for CLI parser and flag options.
"""

from findphone.cli import build_parser


def test_cli_parser_defaults():
    parser = build_parser()
    args = parser.parse_args([])
    assert args.target is None
    assert args.survey is False
    assert args.list is False
    assert args.sound is False
    assert args.redact is False


def test_cli_parser_hunt_positional():
    parser = build_parser()
    args = parser.parse_args(["Pixel_8", "--sound"])
    assert args.target == "Pixel_8"
    assert args.sound is True
    assert args.redact is False


def test_cli_parser_survey_redact():
    parser = build_parser()
    args = parser.parse_args(["--survey", "--redact"])
    assert args.survey is True
    assert args.redact is True
    assert args.target is None


def test_cli_parser_list_flag():
    parser = build_parser()
    args = parser.parse_args(["--list"])
    assert args.list is True
