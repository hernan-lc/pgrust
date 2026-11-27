#[path = "common/mod.rs"]
mod common;
#[path = "dead_pages.rs"]
mod t_dead_pages;
#[path = "debug_zero.rs"]
mod t_debug_zero;
#[path = "helper_affinity_refused.rs"]
mod t_helper_affinity_refused;
#[path = "lazy_cap.rs"]
mod t_lazy_cap;
#[path = "peak_levers.rs"]
mod t_peak_levers;
#[path = "present_scan.rs"]
mod t_present_scan;
#[path = "span_trim.rs"]
mod t_span_trim;
#[path = "thp_cold_pressure.rs"]
mod t_thp_cold_pressure;
#[path = "warm_target.rs"]
mod t_warm_target;
#[path = "warmres_off.rs"]
mod t_warmres_off;

const PROCESS_MODULES: &[&str] = &[
    "dead_pages",
    "debug_zero",
    "helper_affinity_refused",
    "lazy_cap",
    "peak_levers",
    "present_scan",
    "span_trim",
    "thp_cold_pressure",
    "warm_target",
    "warmres_off",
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
