//! Registration guard for gravity_backend_suite. The policy implementation lives in
//! test_registry; this file keeps only the crate-specific lists.

use test_registry::{
    assert_registered, GuardLocation, RegistryConfig, StandalonePolicy, PACKAGE_TESTS,
};

const SUITE: &str = "gravity_backend_suite";
const GUARD: &str = "registered.rs";

const STATIC_SRCS: [&str; 1] = ["src"];

const RIG_STATE: [&str; 11] = [
    "dump::install(",
    "perfmap::install(",
    "cache::reset(",
    "cache::set_budget_bytes(",
    "cache::trim_to(",
    "cache::doom_mappings(",
    "cache::doom_modules(",
    "cache::evict_doomed(",
    "promote::quiesce(",
    "promote::stop(",
    "promote::threads(",
];

const ROOT_ONLY: [&str; 2] = ["#[global_allocator]", "current_exe("];

const SAYS: [&str; 2] = ["process-wide", "process-global"];

const SERIAL: [&str; 4] = ["cancel", "timeout", "v2udf", "av2"];

const PROCESS_STATE: [&str; 40] = [
    "env::set_var",
    "env::remove_var",
    "set_current_dir",
    "panic::set_hook(",
    "panic::take_hook(",
    "/proc/self/",
    "install_spill_factory",
    "set_mem_wait",
    "fp::install(",
    "init_seams",
    "seams_init::",
    "pgtz::set_session_timezone",
    "footprint(",
    "footprint_regions(",
    "forget_arena_draws(",
    "memledger::",
    "budget::",
    "mempolicy::",
    "consts::set(",
    "consts::reset(",
    "mcx::ladder",
    "mcx::revoke",
    "mcx::governor",
    "mcx::global_footprint",
    "set_session_cleanup_sink(",
    "cancelpoll::set_",
    "cancelpoll::probe",
    "fires::",
    "Reservation::",
    "census(",
    "partcache::",
    "arm_part_cache",
    "SetDataDir(",
    "fp_cache_drop_all(",
    "ir_pins",
    "interned()",
    "set_gate_stamps(",
    "set_poll(",
    "set_machine_slice(",
    "set_bind_at_claim(",
];

const MUTABLE: [&str; 6] = ["Atomic", "Cell", "Mutex", "RwLock", "Once", "Lazy"];

const CONFIG: RegistryConfig = RegistryConfig {
    suite: SUITE,
    guard: GUARD,
    static_srcs: &STATIC_SRCS,
    rig_state: &RIG_STATE,
    root_only: &ROOT_ONLY,
    says: &SAYS,
    serial: &SERIAL,
    process_state: &PROCESS_STATE,
    mutable: &MUTABLE,
    paths: PACKAGE_TESTS,
    min_files: 6,
    guard_location: GuardLocation::SuiteModule,
    standalone_policy: StandalonePolicy::AnyDocumentedReason,
    min_shared_modules: 3,
};

#[test]
fn every_test_file_is_registered() {
    assert_registered(&CONFIG);
}
