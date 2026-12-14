use mfv_core::{extract, Session};
use std::{
    env, fs,
    io::{Read, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    match command() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
fn read(path: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("Fichier supérieur à 32 Mio".into());
    }
    Ok(bytes)
}
fn command() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let usage="mfv-core inspect données.mat | extract cours.mlx | run calcul.m [--load entrée.mat] [--save sortie.mat]";
    let op = args.next().ok_or(usage)?;
    let path = args.next().ok_or(usage)?;
    let input = read(&path)?;
    let mut session = Session::default();
    match op.as_str() {
        "inspect" => println!("{}", session.open(&input, false)?["entries"]),
        "extract" => print!("{}", extract(&input)?),
        "run" => {
            let mut save = None;
            while let Some(flag) = args.next() {
                let file = args.next().ok_or(usage)?;
                match flag.as_str() {
                    "--load" => {
                        session.open(&read(&file)?, true)?;
                    }
                    "--save" => save = Some(file),
                    _ => return Err(usage.into()),
                }
            }
            let report = session.run(std::str::from_utf8(&input).map_err(|e| e.to_string())?)?;
            print!("{}", report["text"].as_str().unwrap());
            if let Some(dest) = save {
                let bytes = session.save()?;
                fs::File::create_new(dest)
                    .and_then(|mut f| f.write_all(&bytes))
                    .map_err(|e| e.to_string())?;
            }
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
