mod simulator;
use birchvm_core::{Class, Vm, image};
use std::{
    env,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str = "birchvm run FILE.class --method NAME --descriptor DESC [--arg INT ...] [--class FILE | --classpath DIR] ... [--stats] | birchvm build FILE.class --method NAME --output FILE.bvm | birchvm simulate FILE.bvm";

fn directory(dir: &Path, paths: &mut Vec<PathBuf>, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("Classpath depth limit".into());
    }
    for item in dir.read_dir().map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let kind = item.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            directory(&item.path(), paths, depth + 1)?
        }
        if kind.is_file() && item.path().extension().is_some_and(|ext| ext == "class") {
            let path = item.path().canonicalize().map_err(|e| e.to_string())?;
            if path != paths[0] {
                paths.push(path)
            }
            if paths.len() > 32 {
                return Err("Class limit".into());
            }
        }
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or(USAGE)?;
    let path = args.next().ok_or(USAGE)?;
    if command == "simulate" || (command == "run" && path.ends_with(".bvm")) {
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let mut bytes = Vec::new();
        File::open(&path)
            .and_then(|f| f.take(image::MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        let image = image::Image::parse(&bytes).map_err(|e| format!("{path}: {e:?}"))?;
        let mut board = simulator::Desktop::default();
        image
            .execute(&mut board, 100000)
            .map_err(|e| format!("Simulation: {e:?}"))?;
        println!("Completed at {} ms", board.elapsed_ms);
        return Ok(());
    }
    if command != "run" && command != "build" {
        return Err(USAGE.into());
    }
    let mut output = None;
    let mut stats = false;
    let mut paths = vec![
        Path::new(&path)
            .canonicalize()
            .map_err(|e| format!("{path}: {e}"))?,
    ];
    let (mut name, mut desc) = (None, None);
    let mut values = Vec::new();
    while let Some(flag) = args.next() {
        if flag == "--stats" {
            stats = true;
            continue;
        }
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--output" if command == "build" && output.is_none() => output = Some(value),
            "--class" if paths.len() < 32 => paths.push(value.into()),
            "--classpath" => directory(Path::new(&value), &mut paths, 0)?,
            "--method" if name.is_none() => name = Some(value),
            "--descriptor" if desc.is_none() => desc = Some(value),
            "--arg" if values.len() < 255 => {
                values.push(value.parse::<i32>().map_err(|_| "Expected i32")?)
            }
            _ => return Err(USAGE.into()),
        }
    }
    let name = name.ok_or(USAGE)?;
    let mut files = Vec::new();
    let mut remaining = 16 * 1024 * 1024;
    for file in &paths {
        let mut bytes = Vec::new();
        File::open(file)
            .and_then(|f| f.take(remaining as u64 + 1).read_to_end(&mut bytes))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        if bytes.len() > remaining {
            return Err("Class set exceeds 16 MiB".into());
        }
        remaining -= bytes.len();
        files.push(bytes);
    }
    let classes = files
        .iter()
        .zip(&paths)
        .map(|(bytes, file)| Class::parse(bytes).map_err(|e| format!("{}: {e:?}", file.display())))
        .collect::<Result<Vec<_>, _>>()?;
    if command == "build" {
        if paths.len() != 1 || !values.is_empty() || desc.as_deref().is_some_and(|s| s != "()V") {
            return Err(USAGE.into());
        }
        let target = output.ok_or(USAGE)?;
        if !target.ends_with(".bvm") {
            return Err("Expected .bvm output".into());
        }
        let mut buf = [0; image::MAX_IMAGE];
        let linked =
            image::link(&classes[0], &name, &mut buf).map_err(|e| format!("Link: {e:?}"))?;
        std::fs::write(&target, linked).map_err(|e| e.to_string())?;
        println!("{target} ({} bytes)", linked.len());
        return Ok(());
    }
    let desc = desc.ok_or(USAGE)?;
    let mut vm = Vm::<128, 8192>::default();
    vm.output = Some(|line| println!("{line}"));
    vm.clock = Some(|| {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_nanos() as u64
    });
    let result = vm
        .run_classes(&classes, &name, &desc, &values, 1_000_000)
        .map_err(|e| format!("{path} {name}{desc}: {e:?}"));
    for frame in vm.trace() {
        eprintln!(
            "    at {} method #{} pc={}",
            String::from_utf8_lossy(classes[frame.class].name()),
            frame.method,
            frame.pc
        );
    }
    if stats {
        eprintln!("{:?} free={}", vm.statistics, vm.statistics.free())
    }
    if let Some(v) = result? {
        println!("{v}")
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
