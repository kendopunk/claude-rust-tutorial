//! `cargo ex`: a small helper for finding, checking and running exercises.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

const USAGE: &str = "\
Usage:
  cargo ex <chapter> <exercise>          check one exercise (runs its tests)
  cargo ex run <chapter> <exercise>      run its main()
  cargo ex list [chapter]                list chapters, or one chapter's exercises
  cargo ex progress [chapter]            check everything and show what is left
  cargo ex answer <chapter> <exercise>   print the path of the answer";

type Result<T> = std::result::Result<T, String>;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the runner lives inside the workspace")
}

/// Sorted directory entries whose file name starts with `prefix`.
fn entries(dir: &Path, prefix: &str) -> Result<Vec<PathBuf>> {
    let read = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = read
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| stem(path).starts_with(prefix))
        .collect();
    paths.sort();
    Ok(paths)
}

fn stem(path: &Path) -> &str {
    path.file_stem().and_then(|s| s.to_str()).unwrap_or("")
}

fn number(arg: &str) -> Result<u32> {
    arg.parse()
        .map_err(|_| format!("'{arg}' is not a number\n\n{USAGE}"))
}

fn chapter(n: u32) -> Result<PathBuf> {
    entries(&root().join("chapters"), &format!("ch{n:02}_"))?
        .pop()
        .ok_or_else(|| format!("there is no chapter {n}; try `cargo ex list`"))
}

fn exercise(ch: u32, ex: u32) -> Result<PathBuf> {
    entries(&chapter(ch)?.join("src/bin"), &format!("e{ch:02}_{ex:02}_"))?
        .pop()
        .ok_or_else(|| format!("there is no exercise {ch}.{ex}; try `cargo ex list {ch}`"))
}

/// The path of an exercise file is `<chapter>/src/bin/<name>.rs`, and the
/// chapter's directory name is also its package name.
fn cargo(subcommand: &str, file: &Path) -> Command {
    let package = file.ancestors().nth(3).map(stem).unwrap_or_default();
    let mut cmd = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.current_dir(root()).args([
        subcommand,
        "--quiet",
        "--package",
        package,
        "--bin",
        stem(file),
    ]);
    cmd
}

fn title(file: &Path) -> String {
    let text = fs::read_to_string(file).unwrap_or_default();
    let first = text.lines().next().unwrap_or("");
    first.trim_start_matches("//! # ").to_string()
}

fn execute(subcommand: &str, file: &Path) -> Result<bool> {
    println!("{}", file.strip_prefix(root()).unwrap_or(file).display());
    let status = cargo(subcommand, file)
        .status()
        .map_err(|e| format!("could not start cargo: {e}"))?;
    Ok(status.success())
}

fn list(ch: Option<u32>) -> Result<()> {
    match ch {
        Some(ch) => {
            for file in entries(&chapter(ch)?.join("src/bin"), "e")? {
                println!("{}", title(&file));
            }
        }
        None => {
            for dir in entries(&root().join("chapters"), "ch")? {
                let readme = fs::read_to_string(dir.join("README.md")).unwrap_or_default();
                let heading = readme.lines().next().unwrap_or("").trim_start_matches("# ");
                let count = entries(&dir.join("src/bin"), "e")?.len();
                println!("{heading} [{count}]");
            }
        }
    }
    Ok(())
}

fn progress(ch: Option<u32>) -> Result<()> {
    let chapters = match ch {
        Some(ch) => vec![chapter(ch)?],
        None => entries(&root().join("chapters"), "ch")?,
    };
    let (mut done, mut total) = (0, 0);
    for dir in chapters {
        println!("{}", stem(&dir));
        // Compile the whole chapter in parallel first; checking is quick after that.
        // Failures are expected here: unsolved exercises often don't compile.
        let _ = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .current_dir(root())
            .args(["build", "--quiet", "--tests", "--keep-going"])
            .args(["--package", stem(&dir)])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        for file in entries(&dir.join("src/bin"), "e")? {
            let status = cargo("test", &file)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| format!("could not start cargo: {e}"))?;
            total += 1;
            done += u32::from(status.success());
            let mark = if status.success() { 'x' } else { ' ' };
            println!("  [{mark}] {}", title(&file));
        }
    }
    println!("\n{done} of {total} done");
    Ok(())
}

fn dispatch(args: &[&str]) -> Result<bool> {
    match args {
        ["list"] => list(None).map(|()| true),
        ["list", ch] => list(Some(number(ch)?)).map(|()| true),
        ["progress"] => progress(None).map(|()| true),
        ["progress", ch] => progress(Some(number(ch)?)).map(|()| true),
        ["run", ch, ex] => execute("run", &exercise(number(ch)?, number(ex)?)?),
        ["answer", ch, ex] => {
            let path = exercise(number(ch)?, number(ex)?)?;
            let chapter = path.ancestors().nth(3).map(stem).unwrap_or_default();
            let name = stem(&path).replacen('e', "s", 1);
            println!("appendix/{chapter}/src/bin/{name}.rs");
            Ok(true)
        }
        [ch, ex] => execute("test", &exercise(number(ch)?, number(ex)?)?),
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match dispatch(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
