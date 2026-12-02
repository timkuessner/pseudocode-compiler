use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
};

mod ast;
mod compiler;
mod error;
mod lexer;
mod parser;
mod token;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        fail("usage", "pseudoc <run|build> <file.pseudo>");
    }

    let (command, path) = (args[1].as_str(), &args[2]);

    if command != "run" && command != "build" {
        fail(
            "usage",
            &format!("unknown command '{command}', use run or build"),
        );
    }

    let inputs: Vec<u32> = args[3..]
        .iter()
        .map(|a| {
            a.parse()
                .unwrap_or_else(|_| fail("bad input", &format!("'{a}' is not a number")))
        })
        .collect();

    let src = fs::read_to_string(path).unwrap_or_else(|e| {
        fail("cannot read file", &format!("{path}: {e}"));
    });

    let tokens = lexer::lex(&src).unwrap_or_else(|e| {
        e.report(&src);
        process::exit(1);
    });

    println!("{:#?}", tokens);

    let program = parser::parse(tokens).unwrap_or_else(|e| {
        e.report(&src);
        process::exit(1);
    });

    println!("{:#?}", program);

    let assembly =
        compiler::compile(&program, &inputs).unwrap_or_else(|e| fail("compile error", &e));

    println!("{assembly}");

    let executable = build(path, &assembly).unwrap_or_else(|e| fail("build error", &e));

    if command == "run" {
        let status = Command::new(&executable)
            .status()
            .unwrap_or_else(|e| fail("run error", &format!("{}: {e}", executable.display())));

        process::exit(status.code().unwrap_or(1));
    } else {
        println!("built {}", executable.display());
    }
}

fn build(source_path: &str, assembly: &str) -> Result<PathBuf, String> {
    let stem = Path::new(source_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();

    let dir = Path::new(source_path)
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join("build");

    fs::create_dir_all(&dir).map_err(|e| format!("cannot create '{}': {e}", dir.display()))?;

    let assembly_path = dir.join(format!("{stem}.s"));
    let object_path = dir.join(format!("{stem}.o"));
    let executable_path = dir.join(stem);

    fs::write(&assembly_path, assembly)
        .map_err(|e| format!("{}: {e}", assembly_path.to_str().unwrap_or_default()))?;

    Command::new("as")
        .args([
            "-o",
            object_path.to_str().unwrap_or_default(),
            assembly_path.to_str().unwrap_or_default(),
        ])
        .status()
        .map_err(|e| format!("cannot start 'as': {e}"))?;

    Command::new("ld")
        .args([
            "-o",
            executable_path.to_str().unwrap_or_default(),
            object_path.to_str().unwrap_or_default(),
        ])
        .status()
        .map_err(|e| format!("cannot start 'ld': {e}"))?;

    Ok(executable_path)
}

fn fail(kind: &str, msg: &str) -> ! {
    eprintln!("{}: {msg}", kind.to_uppercase());
    process::exit(1);
}
