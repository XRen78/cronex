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
