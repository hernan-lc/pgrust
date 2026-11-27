#[path = "common/mod.rs"]
mod common;
#[path = "claimer_hold.rs"]
mod t_claimer_hold;
#[path = "claimer_touch.rs"]
mod t_claimer_touch;
#[path = "fine_classes.rs"]
mod t_fine_classes;
#[path = "fit_miss.rs"]
mod t_fit_miss;

const PROCESS_MODULES: [&str; 4] = [
    "claimer_hold",
    "claimer_touch",
    "fine_classes",
    "fit_miss",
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
