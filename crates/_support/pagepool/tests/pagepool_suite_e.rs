#[path = "common/mod.rs"]
mod common;
#[path = "claimer_hold.rs"]
mod t_claimer_hold;
#[path = "commit_rule.rs"]
mod t_commit_rule;
#[path = "fit_tail.rs"]
mod t_fit_tail;
#[path = "grow_guard.rs"]
mod t_grow_guard;
#[path = "helper_affinity_early.rs"]
mod t_helper_affinity_early;
#[path = "hole_fit.rs"]
mod t_hole_fit;
#[path = "huge_asks.rs"]
mod t_huge_asks;
#[path = "runs_any_class.rs"]
mod t_runs_any_class;
#[path = "sim.rs"]
mod t_sim;
#[path = "thp_partial.rs"]
mod t_thp_partial;
#[path = "warmres_on.rs"]
mod t_warmres_on;

const PROCESS_MODULES: &[&str] = &[
    "claimer_hold",
    "commit_rule",
    "fit_tail",
    "grow_guard",
    "helper_affinity_early",
    "hole_fit",
    "huge_asks",
    "runs_any_class",
    "sim",
    "thp_partial",
    "warmres_on",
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
