use std::process::Command;

#[test]
fn prints_the_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_tenure"))
        .output()
        .expect("failed to run tenure");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "tenure 0.1.0"
    );
}
