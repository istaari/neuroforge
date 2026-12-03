use std::process::Command;

#[test]
fn rejects_extra_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["checks", "unexpected"])
        .output()
        .expect("the checks tool should start");

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cargo xtask checks"));
}

#[test]
fn reports_a_cargo_launch_failure() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("checks")
        .env("CARGO", env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("the checks tool should start");

    assert_eq!(output.status.code(), Some(1));
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostics.contains("Could not start `cargo build --workspace`"));
    assert!(!diagnostics.contains("cargo fmt"));
}
