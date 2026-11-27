//! Process-isolated integration tests: these files install overlapping process-wide GUC seams and
//! backing variables, so they cannot share one test process. One suite binary keeps the build graph small
//! while the coordinator re-executes this binary once per module, preserving the old process boundaries.

#[path = "child_guc_bringup.rs"]
mod t_child_guc_bringup;
#[path = "d4682_builtin_index.rs"]
mod t_d4682_builtin_index;
#[path = "file_copy_method_clone.rs"]
mod t_file_copy_method_clone;
#[path = "layered_snapshots.rs"]
mod t_layered_snapshots;
#[path = "session_guc_isolation.rs"]
mod t_session_guc_isolation;
#[path = "worker_bind_publish.rs"]
mod t_worker_bind_publish;

const PROCESS_MODULES: &[&str] = &[
    "child_guc_bringup",
    "d4682_builtin_index",
    "file_copy_method_clone",
    "layered_snapshots",
    "session_guc_isolation",
    "worker_bind_publish",
];
const STANDALONE: &[&str] = &[
    "d4682_builtin_index_unbound",
];

#[test]
fn registered() {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR unset: run under cargo test");
    let mut files = Vec::new();
    for e in std::fs::read_dir(std::path::Path::new(&manifest_dir).join("tests")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs") {
            let stem = p.file_stem().unwrap().to_str().unwrap().to_owned();
            if stem != "guc_suite" {
                files.push(stem);
            }
        }
    }
    files.sort();
    let mut registered: Vec<_> = PROCESS_MODULES.iter().chain(STANDALONE).copied().collect();
    registered.sort();
    assert_eq!(files, registered, "every tests/*.rs file must be registered");
}

#[test]
fn process_isolated_modules() {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR unset: run under cargo test");
    let exe = std::env::current_exe().expect("current test executable");
    let mut failed = Vec::new();
    for stem in PROCESS_MODULES {
        let filter = format!("t_{stem}::");
        let out = std::process::Command::new(&exe)
            .arg(&filter)
            .arg("--ignored")
            .env("CARGO_MANIFEST_DIR", &manifest_dir)
            .output()
            .unwrap_or_else(|e| panic!("spawn {stem}: {e}"));
        if !out.status.success() {
            failed.push(format!(
                "{stem} rc={:?}\nstdout:\n{}\nstderr:\n{}",
                out.status.code(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
