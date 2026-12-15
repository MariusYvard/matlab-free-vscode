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
    let usage="mfv-core simulate modèle.slx [durée pas entrée [nom=valeur ...]] | inspect données.mat | extract cours.mlx | run calcul.m [--load entrée.mat] [--save sortie.mat|sortie.csv|sortie.xlsx] [--variable data]";
    let op = args.next().ok_or(usage)?;
    let path = args.next().ok_or(usage)?;
    let input = read(&path)?;
    let mut session = Session::default();
    let diagram = || {
        mfv_core::diagram_project(&input, |name| {
            let dir = std::path::Path::new(&path).parent()?;
            let files = ["slx", "mdl"].map(|ext| dir.join(format!("{name}.{ext}")));
            let mut found = files.iter().filter(|p| p.exists());
            let target = found.next()?;
            if found.next().is_some() || !target.symlink_metadata().ok()?.is_file() {
                return None;
            }
            read(target.to_str()?).ok()
        })
    };
    match op.as_str() {
        "check" => println!(
            "{}",
            mfv_core::analyze(std::str::from_utf8(&input).map_err(|e| e.to_string())?)
        ),
        "simulate" => {
            let mut model = diagram()?;
            let mut parameter = |default: f64| {
                args.next()
                    .map(|s| s.parse::<f64>().map_err(|_| "Paramètre numérique attendu"))
                    .unwrap_or(Ok(default))
            };
            let (duration, step, input) = (parameter(10.)?, parameter(0.01)?, parameter(1.)?);
            let sys = &mut model["systems"][0];
            for arg in args {
                let (key, value) = arg.split_once('=').ok_or("Paramètre nom=valeur attendu")?;
                if key == "solver" && matches!(value, "adaptive" | "fixed" | "stiff") {
                    sys["solver"] = serde_json::Value::from(value);
                    continue;
                }
                if !sys["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|k| k == key)
                {
                    return Err(format!("Paramètre inconnu {key}"));
                }
                if ["Signal:", "Coeffs:", "LTI:", "Matrix:"]
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
                {
                    sys["bindings"][key] = serde_json::Value::from(value);
                    continue;
                }
                let n = value
                    .parse::<f64>()
                    .map_err(|_| "Paramètre numérique attendu")?;
                sys["bindings"][key] = serde_json::Value::from(n);
            }
            println!("{}", mfv_core::simulate(sys, duration, step, input)?);
        }
        "diagram" => println!("{}", diagram()?),
        "figure" => println!("{}", mfv_core::figure(&input)?),
        "inspect" => println!("{}", session.open(&input, false)?["entries"]),
        "extract" => print!("{}", extract(&input)?),
        "run" => {
            let mut save = None;
            let mut variable = String::from("data");
            let format = |file: &str| match file
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str()
            {
                "csv" => Some(false),
                "xlsx" => Some(true),
                _ => None,
            };
            while let Some(flag) = args.next() {
                let file = args.next().ok_or(usage)?;
                match flag.as_str() {
                    "--load" => {
                        if let Some(excel) = format(&file) {
                            session.import_table("data", &read(&file)?, excel)?;
                        } else {
                            session.open(&read(&file)?, true)?;
                        }
                    }
                    "--variable" => variable = file,
                    "--save" => save = Some(file),
                    _ => return Err(usage.into()),
                }
            }
            let code = std::str::from_utf8(&input).map_err(|e| e.to_string())?;
            let mut files = std::collections::BTreeMap::new();
            let report = loop {
                let result = session.project(code, &files)?;
                let Some(name) = result["missing"].as_str() else {
                    break result;
                };
                let sibling = std::path::Path::new(&path).with_file_name(format!("{name}.m"));
                if !sibling
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 1024 * 1024)
                    || files.contains_key(name)
                {
                    return Err(result["error"].as_str().unwrap().into());
                }
                files.insert(
                    name.to_string(),
                    fs::read_to_string(sibling).map_err(|e| e.to_string())?,
                );
            };
            print!("{}", report["text"].as_str().unwrap());
            if let Some(dest) = save {
                let bytes = if let Some(excel) = format(&dest) {
                    session.export_table(&variable, excel)?
                } else {
                    session.save()?
                };
                fs::File::create_new(dest)
                    .and_then(|mut f| f.write_all(&bytes))
                    .map_err(|e| e.to_string())?;
            }
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
