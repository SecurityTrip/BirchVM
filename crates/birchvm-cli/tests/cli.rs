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

#[test]
fn hardware_profile() {
    fixtures::prepare();
    let class = std::fs::read("../../build/fixtures/Hardware.class").unwrap();
    let parsed = birchvm_core::Class::parse(&class).unwrap();
    let mut buffer = [0; birchvm_core::image::MAX_IMAGE];
    for method in [
        "main",
        "invalid",
        "offline",
        "station",
        "invalidIndex",
        "panel",
        "invalidPanel",
    ] {
        let path = std::env::temp_dir().join(format!("birch-{}-{method}.bvm", std::process::id()));
        let bytes = birchvm_core::image::link(&parsed, method, &mut buffer).unwrap();
        std::fs::write(&path, bytes).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_birchvm"))
            .arg("simulate")
            .arg(&path)
            .output()
            .unwrap();
        std::fs::remove_file(path).unwrap();
        if method == "panel" {
            assert!(result.status.success());
            assert_eq!(bytes[11], 5);
            assert_eq!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .lines()
                    .collect::<Vec<_>>(),
                [
                    "0 ms UART=0",
                    "0 ms UART=0",
                    "0 ms WiFi simulated 192.0.2.123",
                    "0 ms UART=80",
                    "0 ms UART=32",
                    "Completed at 0 ms"
                ]
            );
        } else if method == "station" {
            assert!(result.status.success());
            assert_eq!(bytes[11], 3);
            assert_eq!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .lines()
                    .collect::<Vec<_>>(),
                [
                    "0 ms WiFi simulated 192.0.2.123",
                    "0 ms UART=192",
                    "0 ms UART=0",
                    "0 ms UART=2",
                    "0 ms UART=123",
                    "Completed at 0 ms"
                ]
            );
        } else if method == "main" {
            assert!(result.status.success());
            assert_eq!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .lines()
                    .collect::<Vec<_>>(),
                [
                    "0 ms PWM2=128",
                    "0 ms UART=65",
                    "0 ms I2C scan simulated (no physical bus)",
                    "0 ms I2C[60]=42",
                    "0 ms WiFi simulated",
                    "0 ms UDP=7",
                    "Completed at 0 ms"
                ]
            );
        } else {
            assert!(!result.status.success());
            assert!(
                String::from_utf8(result.stderr)
                    .unwrap()
                    .contains("Platform")
            );
        }
    }
}
