mod clean_incremental;
mod test_registry;
mod workspace_deps;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_usage();
        return ExitCode::from(if args.is_empty() { 2 } else { 0 });
    }

    let root = match workspace_root() {
        Ok(root) => root,
        Err(err) => {
            eprintln!("xtask: {err}");
            return ExitCode::from(1);
        }
    };

    let result = match args[0].as_str() {
        "check" => match args.get(1).map(String::as_str) {
            Some("test-registry") => test_registry::run(&root, &args[2..]),
            Some("workspace-deps") => workspace_deps::run(&root, &args[2..]),
            Some(other) => Err(format!("unknown check command '{other}'")),
            None => Err("missing check command".to_string()),
        },
        "clean-incremental" => clean_incremental::run(&root, &args[1..]),
        other => Err(format!("unknown command '{other}'")),
    };

    match result {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("xtask: {err}");
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  xtask check test-registry");
    eprintln!("  xtask check workspace-deps [--inventory] [--enforce]");
    eprintln!("  xtask clean-incremental [--dry-run]");
}

fn workspace_root() -> Result<PathBuf, String> {
    let mut starts = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    starts.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    for start in starts {
        for ancestor in start.ancestors() {
            if ancestor.join("Cargo.toml").is_file() && ancestor.join("crates").is_dir() {
                return Ok(ancestor.to_path_buf());
            }
        }
    }
    Err("could not locate the workspace root (expected Cargo.toml and crates/)".to_string())
}

pub(crate) fn rel_posix(path: &Path) -> String {
    path.components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
