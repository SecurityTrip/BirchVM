use std::process::Command;
#[path = "../../../tests/fixtures.rs"]
mod fixtures;

#[test]
fn hello_world() {
    fixtures::prepare();
    let output = Command::new(env!("CARGO_BIN_EXE_birchvm"))
        .args([
            "run",
            "../../build/fixtures/HelloWorld.class",
            "--method",
            "main",
            "--descriptor",
            "()V",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"Hello, BirchVM!\n15\n-42\n\n");
}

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

#[test]
fn run_class_directory() {
    fixtures::prepare();
    let output = Command::new(env!("CARGO_BIN_EXE_birchvm"))
        .args([
            "run",
            "../../build/fixtures/ObjectDemo.class",
            "--classpath",
            "../../build/fixtures",
            "--method",
            "evaluate",
            "--descriptor",
            "(I)I",
            "--arg",
            "3",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"32\n");
}
