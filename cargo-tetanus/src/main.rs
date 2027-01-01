//! Builds tetanus from the source packed into this crate and installs it to `~/.tetanus/bin`.

use std::{env, fs, path::{Path, PathBuf}, process::{Command, ExitCode, Stdio}};

const BUNDLE: &str = include_str!("../bundle.txt");
const VERSION: &str = env!("CARGO_PKG_VERSION");

type Res<T> = Result<T, String>;

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    // `cargo tetanus x` runs `cargo-tetanus tetanus x`.
    if args.first().is_some_and(|a| a == "tetanus") {
        args.remove(0);
    }
    let result = match args.first().map(String::as_str) {
        None | Some("install") => install(true),
        Some("--no-wrap") => install(false),
        Some("-V" | "--version") => {
            println!("cargo-tetanus {VERSION}");
            Ok(ExitCode::SUCCESS)
        }
        Some("-h" | "--help") => {
            println!("cargo tetanus              build and install tetanus {VERSION} to ~/.tetanus/bin\ncargo tetanus --no-wrap    the same, without the `blood` wrapper\ncargo tetanus COMMAND ..   run the installed tetanus, as in `cargo tetanus help`");
            Ok(ExitCode::SUCCESS)
        }
        Some(_) => forward(&args),
    };
    result.unwrap_or_else(|e| {
        eprintln!("cargo-tetanus: {e}");
        ExitCode::FAILURE
    })
}

fn home() -> Res<PathBuf> {
    if let Some(h) = env::var_os("TETANUS_HOME").filter(|h| !h.is_empty()) {
        return std::path::absolute(PathBuf::from(h)).map_err(|e| e.to_string());
    }
    let h = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")).ok_or("HOME is not set")?;
    Ok(PathBuf::from(h).join(".tetanus"))
}

fn exe(name: &str) -> String {
    format!("{name}{}", env::consts::EXE_SUFFIX)
}

fn forward(args: &[String]) -> Res<ExitCode> {
    let tool = home()?.join("bin").join(exe("tetanus"));
    if !tool.exists() {
        return Err("tetanus is not installed yet; run `cargo tetanus`".into());
    }
    let s = Command::new(&tool).args(args).status().map_err(|e| format!("{}: {e}", tool.display()))?;
    Ok(ExitCode::from(s.code().unwrap_or(1) as u8))
}

fn install(wrap: bool) -> Res<ExitCode> {
    let home = home()?;
    let bin = home.join("bin");
    // Past our own wrapper, which would call the tool that is being built.
    let path = env::join_paths(env::split_paths(&env::var_os("PATH").unwrap_or_default()).filter(|p| *p != bin))
        .map_err(|e| e.to_string())?;
    need("blood", "--version", &path, "install Blood 0.0.25 or newer: https://blood-lang.org")?;
    need("clang", "--version", &path, "install Clang 16 or newer (macOS: xcode-select --install)")?;

    let src = home.join("src").join(VERSION);
    unpack(&src)?;
    println!("building the Rust half");
    let target = src.join("target");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    run(Command::new(cargo)
        .args(["build", "--quiet", "--release", "--locked", "-p", "tetanus-bridge"])
        .arg("--target-dir").arg(&target)
        .current_dir(src.join("rust"))
        .env_remove("CARGO_BUILD_TARGET"), "cargo build")?;
    let lib = if cfg!(windows) { "tetanus_bridge.lib" } else { "libtetanus_bridge.a" };
    let vendor = src.join("rust/gen/blood/vendor/lib");
    make_dir(&vendor)?;
    copy(&target.join("release").join(lib), &vendor.join(lib))?;

    println!("building the Blood half");
    make_dir(&bin)?;
    let tool = bin.join(exe("tetanus"));
    let new = bin.join(exe("tetanus-new"));
    run(Command::new("blood").args(["build", "--release", "-o"]).arg(&new)
        .current_dir(&src).env("PATH", &path).stdout(Stdio::null()), "blood build")?;
    fs::rename(&new, &tool).map_err(|e| format!("cannot write {}: {e}", tool.display()))?;
    println!("installed {}", tool.display());
    if wrap {
        run(Command::new(&tool).arg("on"), "tetanus on")?;
    }
    Ok(ExitCode::SUCCESS)
}

fn need(program: &str, arg: &str, path: &std::ffi::OsStr, fix: &str) -> Res<()> {
    let found = Command::new(program).arg(arg).env("PATH", path).stdout(Stdio::null()).stderr(Stdio::null()).status();
    match found {
        Ok(s) if s.success() => Ok(()),
        _ => Err(format!("`{program}` was not found; {fix}")),
    }
}

fn run(c: &mut Command, what: &str) -> Res<()> {
    match c.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(_) => Err(format!("`{what}` failed; see above")),
        Err(e) => Err(format!("cannot run `{what}`: {e}")),
    }
}

fn make_dir(p: &Path) -> Res<()> {
    fs::create_dir_all(p).map_err(|e| format!("cannot make {}: {e}", p.display()))
}

fn copy(from: &Path, to: &Path) -> Res<()> {
    fs::copy(from, to).map(|_| ()).map_err(|e| format!("cannot copy {} to {}: {e}", from.display(), to.display()))
}

/// The files in the bundle: `==== LENGTH PATH`, a line break, the content, a line break.
fn files(mut rest: &str) -> Res<Vec<(&str, &str)>> {
    let mut out = Vec::new();
    while !rest.is_empty() {
        let bad = || "the packed source is damaged".to_string();
        let (head, body) = rest.split_once('\n').ok_or_else(bad)?;
        let (len, path) = head.strip_prefix("==== ").and_then(|h| h.split_once(' ')).ok_or_else(bad)?;
        let len: usize = len.parse().map_err(|_| bad())?;
        out.push((path, body.get(..len).ok_or_else(bad)?));
        rest = body.get(len + 1..).ok_or_else(bad)?;
    }
    Ok(out)
}

fn unpack(to: &Path) -> Res<()> {
    for (path, text) in files(BUNDLE)? {
        let p = to.join(path);
        make_dir(p.parent().unwrap_or(to))?;
        fs::write(&p, text).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundle_has_the_tool() {
        let files = super::files(super::BUNDLE).unwrap();
        for want in ["main.blood", "package.blood", "workspace.blood", "rust/Cargo.lock", "rust/scanner.rs", "rust/gen/bridge/src/lib.rs"] {
            assert!(files.iter().any(|(p, t)| *p == want && !t.is_empty()), "{want}");
        }
        assert!(files.iter().all(|(p, _)| !p.starts_with('/') && !p.contains("..")));
    }
}
