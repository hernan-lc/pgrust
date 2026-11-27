#[path = "common/mod.rs"]
mod common;
#[path = "cve.rs"]
mod t_cve;
#[path = "fine_classes.rs"]
mod t_fine_classes;
#[path = "hole_fit_straddle.rs"]
mod t_hole_fit_straddle;
#[path = "lazy_age.rs"]
mod t_lazy_age;
#[path = "lazy_fence.rs"]
mod t_lazy_fence;
#[path = "lazy_free_runs.rs"]
mod t_lazy_free_runs;
#[path = "peak_release.rs"]
mod t_peak_release;

const PROCESS_MODULES: &[&str] = &[
    "cve",
    "fine_classes",
    "hole_fit_straddle",
    "lazy_age",
    "lazy_fence",
    "lazy_free_runs",
    "peak_release",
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
