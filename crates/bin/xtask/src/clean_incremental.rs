//! `xtask clean-incremental`: delete cargo's incremental-compilation caches
//! (`<target>/<profile>/incremental`, plus the target-triple nesting
//! `<target>/<triple>/<profile>/incremental`).
//!
//! Why: with `profile.dev.incremental = true`, every fingerprint generation
//! (profile edits, toolchain switches, feature changes) leaves a full
//! incremental cache behind in `target/`. Measured on Termux: 60G after a
//! handful of profile-changing builds, 14G after one session of crate-local
//! builds — while `target/debug/deps` (the reusable artifacts) was 5.6G.
//! Deleting only the `incremental` dirs frees the bulk of that without a
//! full `cargo clean`: deps rmeta/rlib fingerprints stay valid, so the next
//! build re-checks/rebuilds only what the missing caches force.

use std::fs;
use std::path::{Path, PathBuf};

pub fn run(root: &Path, args: &[String]) -> Result<i32, String> {
    let mut dry_run = false;
    for arg in args {
        match arg.as_str() {
            "--dry-run" => dry_run = true,
            other => return Err(format!("unknown clean-incremental argument '{other}'")),
        }
    }

    let target_dir = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(value) if !value.is_empty() => {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        }
        _ => root.join("target"),
    };
    if !target_dir.is_dir() {
        println!(
            "xtask clean-incremental: {} does not exist, nothing to do",
            target_dir.display()
        );
        return Ok(0);
    }

    let mut dirs = Vec::new();
    collect_incremental_dirs(&target_dir, &target_dir, 0, &mut dirs);
    dirs.sort();

    let mut total: u64 = 0;
    for dir in &dirs {
        let size = dir_size(dir);
        total += size;
        println!(
            "{}{}  {}",
            if dry_run {
                "would remove "
            } else {
                "removing "
            },
            format_size(size),
            dir.display()
        );
    }
    if dirs.is_empty() {
        println!(
            "xtask clean-incremental: no incremental caches under {}",
            target_dir.display()
        );
        return Ok(0);
    }
    if dry_run {
        println!(
            "xtask clean-incremental: {} in {} dir(s) (dry run)",
            format_size(total),
            dirs.len()
        );
        return Ok(0);
    }
    for dir in &dirs {
        fs::remove_dir_all(dir)
            .map_err(|err| format!("could not remove {}: {err}", dir.display()))?;
    }
    println!(
        "xtask clean-incremental: freed {} from {} dir(s)",
        format_size(total),
        dirs.len()
    );
    Ok(0)
}

/// Depth 0..=1 below the target dir: `<target>/<profile>/incremental` and
/// `<target>/<triple>/<profile>/incremental`. Only dirs literally named
/// `incremental` at those depths are candidates.
fn collect_incremental_dirs(base: &Path, dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if !is_dir {
            continue;
        }
        if entry.file_name() == "incremental" && path.parent() != Some(base) {
            out.push(path);
        } else if depth < 2 {
            collect_incremental_dirs(base, &path, depth + 1, out);
        }
    }
}

fn dir_size(dir: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(path) = stack.pop() {
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            if file_type.is_dir() {
                stack.push(entry.path());
            } else if file_type.is_file() {
                total += entry.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    total
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
