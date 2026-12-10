//! Registration guard for lowerv4_suite. The shared policy implementation
//! lives in test_registry; this target keeps only lowerv4's cross-package
//! layout and its stricter standalone-target policy.

use test_registry::{
    assert_registered, GuardLocation, RegistryConfig, RegistryPaths, StandalonePolicy,
    STANDARD_ROOT_ONLY,
};

const LOWERV4_PATHS: RegistryPaths = RegistryPaths {
    tests_dir: "../lowerv4/tests",
    suite_path_prefix: "../../lowerv4/tests/",
    manifest_path_prefix: "../lowerv4/tests/",
};

/// Process-wide state that requires a process-isolated module rather than a
/// shared module. The generic serial/name heuristics do not apply to lowerv4:
/// its shared tests may serialize coordinated rig state explicitly, and names
/// such as core_d1029_grow_cancel are not wall-clock serial tests.
const PROCESS_STATE: [&str; 7] = [
    "pgtz::init_seams",
    "pgtz::set_session_timezone",
    "install_spill_factory",
    "fp::install(",
    "ir_pins",
    "interned()",
    "set_gate_stamps(",
];

const CONFIG: RegistryConfig = RegistryConfig {
    suite: "lowerv4_suite",
    guard: "registered.rs",
    static_srcs: &[],
    rig_state: &[],
    root_only: STANDARD_ROOT_ONLY,
    says: &[],
    serial: &[],
    process_state: &PROCESS_STATE,
    mutable: &[],
    paths: LOWERV4_PATHS,
    min_files: 51,
    min_shared_modules: 51,
    guard_location: GuardLocation::StandaloneTarget,
    standalone_policy: StandalonePolicy::RootOnly,
};

#[test]
fn every_lowerv4_test_file_is_registered() {
    assert_registered(&CONFIG);
}
