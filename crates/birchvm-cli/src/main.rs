use birchvm_core::{Class, Vm};
use std::{env, fs::File, io::Read, process::ExitCode};

const USAGE: &str = "birchvm run FILE.class --method NAME --descriptor DESC [--arg INT ...]";

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    if args.next().as_deref() != Some("run") {
        return Err(USAGE.into());
    }
    let path = args.next().ok_or(USAGE)?;
    let (mut name, mut desc) = (None, None);
    let mut values = Vec::new();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--method" if name.is_none() => name = Some(value),
            "--descriptor" if desc.is_none() => desc = Some(value),
            "--arg" if values.len() < 255 => {
                values.push(value.parse::<i32>().map_err(|_| "Expected i32")?)
            }
            _ => return Err(USAGE.into()),
        }
    }
    let (name, desc) = (name.ok_or(USAGE)?, desc.ok_or(USAGE)?);
    let mut bytes = Vec::new();
    const LIMIT: usize = 16 * 1024 * 1024;
    File::open(&path)
        .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{path}: {e}"))?;
    if bytes.len() > LIMIT {
        return Err("Class exceeds 16 MiB".into());
    }
    let class = Class::parse(&bytes).map_err(|e| format!("{path}: {e:?}"))?;
    if let Some(v) = Vm::<128, 8192>::default()
        .run(&class, &name, &desc, &values, 1_000_000)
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
