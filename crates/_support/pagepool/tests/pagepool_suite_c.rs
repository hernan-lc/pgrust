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
    test_registry::assert_ignored_process_modules(PROCESS_MODULES);
}
