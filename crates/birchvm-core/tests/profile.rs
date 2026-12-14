use birchvm_core::{Class, Error, Vm};
use std::fs;

#[path = "../../../tests/fixtures.rs"]
mod fixtures;

#[test]
fn existing_class_and_slot_bounds() {
    let sample = fixture("Arithmetic");
    let class = Class::parse(&sample).unwrap();
    assert_eq!(class.name(), b"Arithmetic");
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
    let sample = fixture("Arithmetic");
    for n in 0..sample.len() {
        assert!(Class::parse(&sample[..n]).is_err(), "prefix {n}")
    }
}

fn fixture(name: &str) -> Vec<u8> {
    fixtures::prepare();
    fs::read(format!("../../build/fixtures/{name}.class")).expect("Run gradlew oracle first")
}

#[test]
fn openjdk_vectors() {
    fixtures::prepare();
    let vectors = fs::read_to_string("../../build/oracle.txt").expect("Run gradlew oracle first");
    let mut vm = Vm::<128, 8192>::default();
    assert!(vectors.lines().count() >= 441);
    let inputs = object_inputs();
    let objects = classes(&inputs);
    for line in vectors.lines() {
        let mut parts = line.split_whitespace();
        let name = parts.next().unwrap();
        let data = fixture(name);
        let class = Class::parse(&data).unwrap();
        let method = parts.next().unwrap();
        let desc = parts.next().unwrap();
        let expected = parts.next().unwrap().parse::<i32>().unwrap();
        let args: Vec<i32> = parts.map(|v| v.parse().unwrap()).collect();
        assert_eq!(
            vm.run_classes(
                if name == "ObjectDemo" {
                    &objects
                } else {
                    std::slice::from_ref(&class)
                },
                method,
                desc,
                &args,
                1_000_000
            ),
            Ok(Some(expected)),
            "{line}"
        );
    }
}

#[test]
fn uncaught_trace() {
    let data = fixture("Faults");
    let class = Class::parse(&data).unwrap();
    let mut vm = Vm::<4, 64>::default();
    assert_eq!(
        vm.run(&class, "uncaught", "(I)I", &[0], 100),
        Err(Error::DivisionByZero)
    );
    assert_eq!(vm.trace().iter().map(|t| t.pc).collect::<Vec<_>>(), [3, 1]);
    assert_eq!(vm.run(&class, "guarded", "(I)I", &[0], 100), Ok(Some(42)));
    assert!(vm.trace().is_empty());
}

#[test]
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
    assert_eq!(vm.run(&class, "array", "(I)I", &[1], 50), Ok(Some(1)));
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

#[test]
fn bounded_array_heap_and_reuse() {
    let bytes = fixture("ArraySum");
    let class = Class::parse(&bytes).unwrap();
    let mut vm = Vm::<4, 64, 102>::default();
    let mut run = |method: &str, n| vm.run(&class, method, "(I)I", &[n], 10000);
    assert_eq!(run("calculate", 100), Ok(Some(5050)));
    for n in [101, i32::MAX] {
        assert_eq!(run("calculate", n), Err(Error::HeapLimit));
    }
    assert_eq!(run("calculate", -1), Err(Error::NegativeArraySize));
    assert_eq!(run("empty", 51), Ok(Some(0)));
    assert_eq!(run("empty", 52), Ok(Some(0)));
    for method in ["read", "write"] {
        for i in [-1, 1, i32::MAX] {
            assert_eq!(run(method, i), Err(Error::ArrayBounds));
        }
    }
    assert_eq!(run("write", 0), Ok(Some(9)));
    assert_eq!(run("read", 0), Ok(Some(0)));
    assert_eq!(run("alias", 42), Ok(Some(42)));
    assert_eq!(
        vm.run(&class, "missing", "()I", &[], 100),
        Err(Error::NullPointer)
    );
    assert_eq!(
        vm.run(&class, "update", "([II)[I", &[0, 1], 100),
        Err(Error::Signature)
    );
    assert!(matches!(
        vm.run(&class, "unsupported", "(I)I", &[1], 50),
        Err(Error::UnsupportedOpcode { byte: 0xbd, .. })
    ));
}

#[test]
fn malformed_array_operands() {
    let original = fixture("ArraySum");
    // Match javac's read(int) body. Substitute iload_0, iload_1 or baload.
    let code = [0x04, 0xbc, 10, 0x4c, 0x2b, 0x1a, 0x2e, 0xac];
    let start = original
        .windows(code.len())
        .position(|w| w == code)
        .unwrap();
    for (offset, byte) in [(4, 0x1a), (4, 0x1b), (6, 0x33)] {
        let mut bytes = original.clone();
        bytes[start + offset] = byte;
        let class = Class::parse(&bytes).unwrap();
        assert_eq!(
            Vm::<1, 8, 3>::default().run(&class, "read", "(I)I", &[0], 100),
            Err(Error::TypeMismatch)
        );
    }
}

fn object_inputs() -> Vec<Vec<u8>> {
    "ObjectDemo MathUtils CycleA CycleB Base Plus Times Link Operation NamedOperation Order First Second DefaultImpl"
        .split_whitespace()
        .map(fixture)
        .collect()
}

fn classes(inputs: &[Vec<u8>]) -> Vec<Class<'_>> {
    inputs
        .iter()
        .map(|bytes| Class::parse(bytes).unwrap())
        .collect()
}

#[test]
fn object_lifecycle() {
    let inputs = object_inputs();
    let set = classes(&inputs);
    let mut vm = Vm::<16, 128, 64>::default();
    for _ in 0..2 {
        assert_eq!(
            vm.run_classes(&set, "defaults", "(I)I", &[3], 1000),
            Ok(Some(144))
        );
        assert_eq!(
            vm.run_classes(&set, "once", "()I", &[], 1000),
            Ok(Some(1025))
        );
        assert_eq!(
            vm.run_classes(&set, "cycle", "()I", &[], 1000),
            Ok(Some(32))
        );
        assert_eq!(
            vm.run_classes(&set, "calculate", "(I)I", &[10], 1000),
            Ok(Some(110))
        );
        assert_eq!(
            vm.run_classes(&set, "evaluate", "(I)I", &[3], 1000),
            Ok(Some(32))
        );
        assert_eq!(
            vm.run_classes(&set, "evaluate", "(I)I", &[-3], 1000),
            Ok(Some(-18))
        );
        assert_eq!(
            vm.run_classes(&set, "badCast", "()I", &[], 1000),
            Err(Error::ClassCast)
        );
        assert_eq!(
            vm.run_classes(&set, "missing", "()I", &[], 1000),
            Err(Error::NullPointer)
        );
    }
    assert_eq!(
        Vm::<16, 128, 3>::default().run_classes(&set, "once", "()I", &[], 1000),
        Err(Error::HeapLimit)
    );
    assert_eq!(
        vm.run(&set[0], "once", "()I", &[], 1000),
        Err(Error::ExternalCall)
    );
    let duplicate_inputs = [inputs[0].clone(), inputs[0].clone()];
    let duplicates = classes(&duplicate_inputs);
    assert_eq!(
        vm.run_classes(&duplicates, "once", "()I", &[], 1000),
        Err(Error::DuplicateClass)
    );
}

#[test]
fn linkage_errors() {
    let mut vm = Vm::<16, 128>::default();
    let mut class = fixture("Plus");
    // Make the superclass entry point to Plus itself.
    let at = class.windows(6).position(|w| w == b"\x00\x04Base").unwrap();
    class[at + 2..at + 6].copy_from_slice(b"Plus");
    let cycle = Class::parse(&class).unwrap();
    assert_eq!(
        vm.run(&cycle, "test", "()V", &[], 100),
        Err(Error::CircularHierarchy)
    );

    let mut inputs = object_inputs();
    let at = inputs[0]
        .windows(8)
        .position(|w| w.starts_with(&[0x2a, 0x1b, 0xb9]) && w.ends_with(&[2, 0, 0xac]))
        .unwrap();
    inputs[0][at + 6] = 1;
    let set = classes(&inputs);
    assert_eq!(
        vm.run_classes(&set, "evaluate", "(I)I", &[3], 1000),
        Err(Error::Format)
    );
    assert_eq!(
        Vm::<1, 64>::default().run_classes(&set, "once", "()I", &[], 100),
        Err(Error::FrameLimit)
    );
}

#[test]
fn gc_roots_and_cycles() {
    let bytes = fixture("Memory");
    let class = Class::parse(&bytes).unwrap();
    let mut vm = Vm::<16, 128, 48>::default();
    assert_eq!(
        vm.run(&class, "stress", "(I)I", &[10000], 1_000_000),
        Ok(Some(38))
    );
    assert_eq!(vm.statistics.collected, 20001);
    assert_eq!(vm.statistics.reachable, 4);
    assert_eq!(vm.statistics.used, 15);
    assert!(vm.statistics.cycles > 100);
    assert_eq!(
        vm.run(&class, "live", "(I)I", &[13], 10000),
        Err(Error::HeapLimit)
    );
    assert_eq!(vm.run(&class, "live", "(I)I", &[12], 10000), Ok(Some(66)));
    vm.gc_enabled = false;
    assert_eq!(
        vm.run(&class, "stress", "(I)I", &[10], 10000),
        Err(Error::HeapLimit)
    );
}

#[test]
fn embedded_function_calls() {
    use birchvm_core::{
        Result,
        image::{Image, MAX_IMAGE, Platform, link},
    };
    #[derive(Default)]
    struct Output(Vec<i32>);
    impl Platform for Output {
        fn write(&mut self, _: i32, _: i32) -> Result<()> {
            Err(Error::Platform)
        }
        fn sleep(&mut self, _: i32) -> Result<()> {
            Err(Error::Platform)
        }
        fn uart(&mut self, n: i32) -> Result<()> {
            self.0.push(n);
            Ok(())
        }
    }
    let bytes = fixture("Hardware");
    let class = Class::parse(&bytes).unwrap();
    let mut buffer = [0; MAX_IMAGE];
    let mut run = |method, steps| {
        let data = link(&class, method, &mut buffer)?;
        assert_eq!(data[5], 2);
        let mut output = Output::default();
        Image::parse(data)?.execute(&mut output, steps)?;
        Ok(output.0)
    };
    assert_eq!(run("calls", 1000), Ok(vec![80, 1]));
    assert_eq!(run("calls", 20), Err(Error::StepLimit));
    assert_eq!(run("deepest", 1000), Ok(vec![1]));
    assert_eq!(run("overflow", 1000), Err(Error::FrameLimit));
    assert_eq!(run("recurse", 1000), Err(Error::FrameLimit));
}

#[test]
fn linked_blink() {
    use birchvm_core::{
        Result,
        image::{Image, MAX_IMAGE, Platform, link},
    };
    #[derive(Default)]
    struct Capture {
        events: Vec<(i32, i32, i32)>,
        ms: i32,
    }
    impl Platform for Capture {
        fn write(&mut self, pin: i32, level: i32) -> Result<()> {
            self.events.push((self.ms, pin, level));
            Ok(())
        }
        fn sleep(&mut self, n: i32) -> Result<()> {
            self.ms += n;
            Ok(())
        }
        fn uart(&mut self, _: i32) -> Result<()> {
            Err(Error::Platform)
        }
    }
    let bytes = fixture("JavaBlink");
    let class = Class::parse(&bytes).unwrap();
    let mut buffer = [0; MAX_IMAGE];
    let linked = link(&class, "main", &mut buffer).unwrap();
    let mut host = Capture::default();
    let image = Image::parse(linked).unwrap();
    assert_eq!(image.execute(&mut host, 2), Err(Error::StepLimit));
    image.execute(&mut host, 1000).unwrap();
    assert_eq!(host.ms, 2000);
    assert_eq!(
        host.events,
        (0..8).map(|i| (250 * i, 2, i % 2)).collect::<Vec<_>>()
    );
    for i in 0..linked.len() {
        assert!(Image::parse(&linked[..i]).is_err());
        let mut bad = linked.to_vec();
        bad[i] ^= 1;
        assert!(Image::parse(&bad).is_err());
    }
}
