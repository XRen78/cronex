use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_cronex")
}

#[test]
fn explain_next_and_validate_cli() {
    let exp = Command::new(bin())
        .args(["explain", "*/15 9-17 * * 1-5"])
        .output()
        .unwrap();
    assert!(exp.status.success());
    let exp_out = String::from_utf8_lossy(&exp.stdout);
    assert!(exp_out.contains("0, 15, 30, 45"));
    assert!(exp_out.contains("Mon, Tue, Wed, Thu, Fri"));

    let nxt = Command::new(bin())
        .args(["next", "@daily", "--count", "3"])
        .output()
        .unwrap();
    assert!(nxt.status.success());
    assert_eq!(String::from_utf8_lossy(&nxt.stdout).lines().count(), 3);

    let bad = Command::new(bin())
        .args(["validate", "99 * * * *"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));
}

#[test]
fn next_from_repeats_readme_example_and_excludes_matching_start() {
    let output = Command::new(bin())
        .args([
            "next",
            "0 9 * * 1",
            "--count",
            "3",
            "--from",
            "2026-12-14T09:00:00Z",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            " 1. 2026-12-21 09:00 UTC (Mon)\n",
            " 2. 2026-12-28 09:00 UTC (Mon)\n",
            " 3. 2027-01-04 09:00 UTC (Mon)\n",
        ),
    );
}

#[test]
fn next_from_accepts_pre_epoch_leap_date_and_advances_past_partial_minute() {
    let output = Command::new(bin())
        .args(["next", "* * * * *", "--from", "1968-02-29T23:59:59Z", "-n", "1"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        " 1. 1968-03-01 00:00 UTC (Fri)\n",
    );
}

fn assert_next_usage_error(args: &[&str], message: &str) {
    let output = Command::new(bin())
        .args(["next", "@daily"])
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{args:?}");
    assert!(output.stdout.is_empty(), "{args:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "{args:?}: {stderr}");
}

#[test]
fn next_from_rejects_bad_options_and_timestamps() {
    let valid = "2024-02-29T00:00:00Z";
    assert_next_usage_error(&["--from"], "Missing value for --from");
    assert_next_usage_error(&["--from", "--count", "2"], "Missing value for --from");
    assert_next_usage_error(
        &["--from", valid, "--from", valid],
        "--from may be specified only once",
    );
    for value in [
        "0000-01-01T00:00:00Z",
        "1900-02-29T00:00:00Z",
        "2024-04-31T00:00:00Z",
        "2024-00-01T00:00:00Z",
        "2024-01-00T00:00:00Z",
    ] {
        assert_next_usage_error(&["--from", value], "invalid UTC calendar date");
    }
    for value in [
        "2024-02-29T24:00:00Z",
        "2024-02-29T00:60:00Z",
        "2024-02-29T00:00:60Z",
    ] {
        assert_next_usage_error(&["--from", value], "invalid UTC time");
    }
    for value in [
        "2024-02-29",
        "2024-02-29T00:00:00+00:00",
        "2024-02-29T00:00:00.0Z",
        "2024-02-29T00:00:0éZ",
    ] {
        assert_next_usage_error(&["--from", value], "expected YYYY-MM-DDTHH:MM:SSZ");
    }
}
