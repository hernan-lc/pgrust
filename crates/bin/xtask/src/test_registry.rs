use std::fs;
use std::path::{Path, PathBuf};

const SHARED: &str = "crates/_support/test_registry/src/lib.rs";
const REFERENCE_TREE: &str = "postgres-18.6-reference";

pub(crate) fn run(root: &Path, args: &[String]) -> Result<i32, String> {
    if !args.is_empty() {
        return Err(format!(
            "check test-registry takes no arguments, got {:?}",
            args
        ));
    }

    let mut files = Vec::new();
    collect_rs_files(&root.join("crates"), &mut files)
        .map_err(|err| format!("cannot scan crates/: {err}"))?;
    files.sort();

    // Keep the literals split: this checker scans its own source tree, and a
    // contiguous literal here would look like a private copy of the machinery.
    let needles = [
        (concat!("fn ", "standalone_reason("), "registration policy"),
        (
            concat!("fn ", "process_module_stems("),
            "PROCESS_MODULES parser",
        ),
        (
            concat!("fn ", "pub_statics("),
            "process-wide statics scanner",
        ),
    ];

    let mut bad = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(root)
            .map_err(|err| format!("{} escapes the workspace root: {err}", path.display()))?;
        let rel_text = crate::rel_posix(rel);
        if rel_text == SHARED
            || rel
                .components()
                .any(|part| part.as_os_str() == REFERENCE_TREE)
        {
            continue;
        }
        let bytes =
            fs::read(&path).map_err(|err| format!("{}: cannot read: {err}", path.display()))?;
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };

        if rel.file_name().is_some_and(|name| name == "registered.rs")
            && rel
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "tests")
            && !text.contains("test_registry")
        {
            bad.push(format!(
                "{rel_text}: registration guard does not use test_registry"
            ));
        }
        for (needle, what) in needles {
            if text.contains(needle) {
                bad.push(format!(
                    "{rel_text}: private copy of {what}; use test_registry"
                ));
            }
        }
    }

    if bad.is_empty() {
        println!("test registration DRY check ok");
        Ok(0)
    } else {
        eprintln!("test registration DRY check failed:");
        eprintln!("{}", bad.join("\n"));
        Ok(1)
    }
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            collect_rs_files(&path, out)?;
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}
