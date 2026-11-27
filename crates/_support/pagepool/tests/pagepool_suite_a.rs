#[path = "common/mod.rs"]
mod common;
#[path = "cross_thread.rs"]
mod t_cross_thread;
#[path = "free_present.rs"]
mod t_free_present;
#[path = "helper_affinity.rs"]
mod t_helper_affinity;
#[path = "purger.rs"]
mod t_purger;
#[path = "span_fit.rs"]
mod t_span_fit;
#[path = "span_move.rs"]
mod t_span_move;
#[path = "warmres_age.rs"]
mod t_warmres_age;

const PROCESS_MODULES: &[&str] = &[
    "cross_thread",
    "free_present",
    "helper_affinity",
    "purger",
    "span_fit",
    "span_move",
    "warmres_age",
];

#[test]
fn process_isolated_modules() {
    let exe = std::env::current_exe().expect("current test executable");
    let mut failed = Vec::new();
    for stem in PROCESS_MODULES {
        let filter = format!("t_{stem}::");
        let out = std::process::Command::new(&exe)
            .arg(&filter)
            .arg("--ignored")
            .arg("--test-threads=1")
            .env("CARGO_MANIFEST_DIR", env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap_or_else(|e| panic!("spawn {stem}: {e}"));
        if !out.status.success() {
            failed.push(format!(
                "{stem} rc={:?}
stdout:
{}
stderr:
{}",
                out.status.code(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("
"));
}
