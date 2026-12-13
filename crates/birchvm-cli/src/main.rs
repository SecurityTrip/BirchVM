use birchvm_core::{Class, Vm};
use std::{
    env,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str = "birchvm run FILE.class --method NAME --descriptor DESC [--arg INT ...] [--class FILE | --classpath DIR] ...";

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
    if args.next().as_deref() != Some("run") {
        return Err(USAGE.into());
    }
    let path = args.next().ok_or(USAGE)?;
    let mut paths = vec![
        Path::new(&path)
            .canonicalize()
            .map_err(|e| format!("{path}: {e}"))?,
    ];
    let (mut name, mut desc) = (None, None);
    let mut values = Vec::new();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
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
    let (name, desc) = (name.ok_or(USAGE)?, desc.ok_or(USAGE)?);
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
    if let Some(v) = Vm::<128, 8192>::default()
        .run_classes(&classes, &name, &desc, &values, 1_000_000)
        .map_err(|e| format!("{path} {name}{desc}: {e:?}"))?
    {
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
