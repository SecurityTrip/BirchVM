use std::{path::Path, process::Command, sync::Once};

/// Prepare shared class files on a fresh checkout. After editing Java sources,
/// run the Gradle build to refresh both fixtures and OpenJDK output.
pub fn prepare() {
    static READY: Once = Once::new();
    READY.call_once(|| {
        if Path::new("../../build/oracle.txt").is_file()
            && Path::new("../../build/fixtures/Hardware.class").is_file()
            && Path::new("../../build/fixtures/JavaBlink.class").is_file()
            && Path::new("../../build/fixtures/HelloWorld.class").is_file()
            && Path::new("../../build/fixtures/Faults.class").is_file()
            && Path::new("../../build/fixtures/Memory.class").is_file()
            && Path::new("../../build/fixtures/ObjectDemo.class").is_file()
            && Path::new("../../build/fixtures/ArraySum.class").is_file()
            && Path::new("../../build/fixtures/Arithmetic.class").is_file()
        {
            return;
        }
        let mut command = if cfg!(windows) {
            Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gradlew.bat"))
        } else {
            let mut bash = Command::new("bash");
            bash.arg("gradlew");
            bash
        };
        let status = command
            .current_dir("../..")
            .arg("oracle")
            .status()
            .expect("Run gradlew oracle first");
        assert!(status.success(), "Fixture compilation failed");
    });
}
