#[path = "common/mod.rs"]
mod common;
#[path = "claimer_touch.rs"]
mod t_claimer_touch;
#[path = "fast_release.rs"]
mod t_fast_release;
#[path = "fit_miss.rs"]
mod t_fit_miss;
#[path = "free_runs_release.rs"]
mod t_free_runs_release;
#[path = "microbench.rs"]
mod t_microbench;
#[path = "small_bench.rs"]
mod t_small_bench;
#[path = "span_resize_small.rs"]
mod t_span_resize_small;
#[path = "thp_cold.rs"]
mod t_thp_cold;

const PROCESS_MODULES: &[&str] = &[
    "claimer_touch",
    "fast_release",
    "fit_miss",
    "free_runs_release",
    "microbench",
    "small_bench",
    "span_resize_small",
    "thp_cold",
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
