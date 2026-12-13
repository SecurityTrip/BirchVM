use birchvm_core::{Class, Error, Vm};
use std::fs;

const SAMPLE: &[u8] = include_bytes!("../../../samples/Main.class");

#[test]
fn existing_class_and_slot_bounds() {
    let class = Class::parse(SAMPLE).unwrap();
    assert_eq!(class.name(), b"Main");
    assert_eq!(
        Vm::<1, 5>::default().run(&class, "calculate", "(II)I", &[10, 20], 100),
        Ok(Some(150))
    );
    assert_eq!(
        Vm::<1, 4>::default().run(&class, "calculate", "(II)I", &[10, 20], 100),
        Err(Error::SlotLimit)
    );
    assert_eq!(
        Vm::<1, 5>::default().run(&class, "calculate", "(II)I", &[10], 100),
        Err(Error::Signature)
    );
}

#[test]
fn rejects_truncated_class() {
    for n in 0..SAMPLE.len() {
        assert!(Class::parse(&SAMPLE[..n]).is_err(), "prefix {n}")
    }
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(format!("../../build/fixtures/{name}.class")).expect("Run gradlew oracle first")
}

#[test]
#[ignore = "requires gradlew oracle; run cargo test --workspace -- --include-ignored"]
fn openjdk_vectors() {
    let vectors = fs::read_to_string("../../build/oracle.txt").expect("Run gradlew oracle first");
    let mut vm = Vm::<128, 8192>::default();
    assert!(vectors.lines().count() >= 372);
    for line in vectors.lines() {
        let mut parts = line.split_whitespace();
        let data = fixture(parts.next().unwrap());
        let class = Class::parse(&data).unwrap();
        let method = parts.next().unwrap();
        let desc = parts.next().unwrap();
        let expected = parts.next().unwrap().parse::<i32>().unwrap();
        let args: Vec<i32> = parts.map(|v| v.parse().unwrap()).collect();
        assert_eq!(
            vm.run(&class, method, desc, &args, 1_000_000),
            Ok(Some(expected)),
            "{line}"
        );
    }
}

#[test]
#[ignore = "requires gradlew oracle; run cargo test --workspace -- --include-ignored"]
fn failures_and_reuse() {
    let mut vm = Vm::<4, 64>::default();
    let data = fixture("RecursiveFactorial");
    let rec = Class::parse(&data).unwrap();
    assert_eq!(
        vm.run(&rec, "calculate", "(I)I", &[5], 100),
        Err(Error::FrameLimit)
    );
    let bytes = fixture("Profile");
    let class = Class::parse(&bytes).unwrap();
    assert_eq!(
        vm.run(&class, "spin", "()I", &[], 50),
        Err(Error::StepLimit)
    );
    assert_eq!(
        vm.run(&class, "unsupported", "(I)I", &[1], 50),
        Err(Error::ExternalCall)
    );
    assert!(matches!(
        vm.run(&class, "array", "(I)I", &[1], 50),
        Err(Error::UnsupportedOpcode { byte: 0xbc, .. })
    ));
    assert_eq!(
        vm.run(&class, "div", "(II)I", &[1, 0], 50),
        Err(Error::DivisionByZero)
    );
    assert_eq!(
        vm.run(&class, "div", "(II)I", &[i32::MIN, -1], 50),
        Ok(Some(i32::MIN))
    );
    assert_eq!(vm.run(&class, "noop", "(I)V", &[7], 50), Ok(None));
}

#[test]
#[ignore = "requires gradlew oracle; run cargo test --workspace -- --include-ignored"]
fn branch_into_operand() {
    let mut bytes = fixture("Factorial");
    // Retarget javac's loop back edge to the first byte of its own offset.
    let pc = bytes.windows(2).position(|w| w == [0xa7, 0xff]).unwrap();
    bytes[pc + 1..pc + 3].copy_from_slice(&1i16.to_be_bytes());
    let class = Class::parse(&bytes).unwrap();
    assert_eq!(
        Vm::<4, 64>::default().run(&class, "calculate", "(I)I", &[5], 100),
        Err(Error::Branch)
    );
}
