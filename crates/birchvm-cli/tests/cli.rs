use std::process::Command;

#[test]
fn run_sample() {
    let output = Command::new(env!("CARGO_BIN_EXE_birchvm"))
        .args([
            "run",
            "../../samples/Main.class",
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
