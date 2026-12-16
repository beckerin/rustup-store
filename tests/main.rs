use std::process::Command;

#[test]
fn main_prints_hello_world() {
    let output = Command::new(env!("CARGO_BIN_EXE_rust-testing"))
        .output()
        .expect("failed to run binary");

    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Hello, world!\n");
}
