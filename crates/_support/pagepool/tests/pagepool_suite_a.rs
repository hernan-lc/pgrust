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
    test_registry::assert_ignored_process_modules(PROCESS_MODULES);
}
