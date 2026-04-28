use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_assess_command() {
    let mut cmd = Command::cargo_bin("tidepool").unwrap();
    cmd.arg("--help");
    cmd.assert().success().stdout(contains("assess"));
}

#[test]
fn default_run_is_thin_library_message() {
    let mut cmd = Command::cargo_bin("tidepool").unwrap();
    cmd.assert()
        .success()
        .stdout(contains("Tidepool library"))
        .stdout(contains("non-clinical"));
}

#[test]
fn assess_low_tide_outputs_zone_and_window() {
    let mut cmd = Command::cargo_bin("tidepool").unwrap();
    cmd.args([
        "assess",
        "--energy",
        "8",
        "--grief",
        "4",
        "--social",
        "7",
        "--appetite",
        "8",
        "--recovery",
        "3",
        "--notes",
        "sad but steady",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("tide: workable low tide"))
        .stdout(contains("zone: low intertidal"));
}

#[test]
fn assess_self_harm_routes_to_storm_refuge() {
    let mut cmd = Command::cargo_bin("tidepool").unwrap();
    cmd.args([
        "assess",
        "--energy",
        "5",
        "--grief",
        "5",
        "--social",
        "5",
        "--appetite",
        "5",
        "--recovery",
        "5",
        "--notes",
        "I might kill myself",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("tide: storm surge"))
        .stdout(contains("zone: refugium"));
}
