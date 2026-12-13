use std::process::Command;
#[path = "../../../tests/fixtures.rs"]
mod fixtures;

#[test]
fn run_sample() {
    fixtures::prepare();
    let output = Command::new(env!("CARGO_BIN_EXE_birchvm"))
        .args([
            "run",
            "../../build/fixtures/Arithmetic.class",
            "--method",
            "calculate",
            "--descriptor",
            "(II)I",
            "--arg",
            "10",
            "--arg",
            "20",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"150\n");
}
