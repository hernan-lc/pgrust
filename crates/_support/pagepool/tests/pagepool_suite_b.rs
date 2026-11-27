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
    test_registry::assert_ignored_process_modules(PROCESS_MODULES);
}
