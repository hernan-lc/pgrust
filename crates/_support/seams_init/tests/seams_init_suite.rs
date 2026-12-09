//! Process-isolated integration tests: several modules install process-wide builtin or seam state, so they
//! cannot share one test process. One suite binary keeps the build graph small while the coordinator below
//! re-executes this binary once per module, preserving the former one-process-per-file semantics.

#[path = "extra_builtins.rs"]
mod t_extra_builtins;
#[path = "lint_alloc.rs"]
mod t_lint_alloc;
#[path = "lint_determinism.rs"]
mod t_lint_determinism;
#[path = "lint_seam_installs.rs"]
mod t_lint_seam_installs;
#[path = "lint_walker_arms.rs"]
mod t_lint_walker_arms;
#[path = "membroker_builtins.rs"]
mod t_membroker_builtins;
#[path = "test_modules.rs"]
mod t_test_modules;

const PROCESS_MODULES: &[&str] = &[
    "extra_builtins",
    "lint_alloc",
    "lint_determinism",
    "lint_seam_installs",
    "lint_walker_arms",
    "membroker_builtins",
    "test_modules",
];

pub(crate) fn test_filter_present() -> bool {
    test_registry::test_filter_present("SEAMS_INIT_ISO_CHILD")
}

#[test]
fn process_isolated_modules() {
    test_registry::assert_process_modules("SEAMS_INIT_ISO_CHILD", PROCESS_MODULES);
}

#[test]
fn registered() {
    let mut files = Vec::new();
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR unset: run under cargo test");
    for e in std::fs::read_dir(std::path::Path::new(&manifest_dir).join("tests")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs") {
            let stem = p.file_stem().unwrap().to_str().unwrap().to_owned();
            if stem != "seams_init_suite" {
                files.push(stem);
            }
        }
    }
    files.sort();
    let mut registered: Vec<_> = PROCESS_MODULES.to_vec();
    registered.sort();
    assert_eq!(
        files, registered,
        "every tests/*.rs file must be registered"
    );
}
