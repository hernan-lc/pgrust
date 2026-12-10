//! gravity_fn's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_fn --test gravity_fn_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
// Per-module `mod common;` copies are the test_registry pattern (each module
// carries its own copy of the shared helpers); clippy's duplicate-mod lint
// would restructure the suite for no gain.
#![allow(clippy::duplicate_mod)]
#[path = "agg_final.rs"]
mod t_agg_final;
#[path = "d2311_int_sign.rs"]
mod t_d2311_int_sign;
#[path = "d314_guarded.rs"]
mod t_d314_guarded;
#[path = "d4113_scratch_unwind.rs"]
mod t_d4113_scratch_unwind;
#[path = "registered.rs"]
mod t_registered;

#[path = "differential.rs"]
mod t_differential;
#[path = "fresh_vs_scratch.rs"]
mod t_fresh_vs_scratch;
#[path = "ledger2_op_arena.rs"]
mod t_ledger2_op_arena;
#[path = "m5_e1_slot_bank.rs"]
mod t_m5_e1_slot_bank;
#[path = "pool_op_arena.rs"]
mod t_pool_op_arena;
#[path = "result_life.rs"]
mod t_result_life;
#[path = "srf_differential.rs"]
mod t_srf_differential;
#[path = "statement_arm.rs"]
mod t_statement_arm;
#[path = "tiers.rs"]
mod t_tiers;

pub(crate) fn test_filter_present() -> bool {
    test_registry::test_filter_present("GRAVITY_FN_ISO_CHILD")
}

const PROCESS_MODULES: &[&str] = &[
    "differential",
    "fresh_vs_scratch",
    "ledger2_op_arena",
    "m5_e1_slot_bank",
    "pool_op_arena",
    "result_life",
    "srf_differential",
    "statement_arm",
    "tiers",
];

#[test]
fn process_isolated_modules() {
    test_registry::assert_process_modules("GRAVITY_FN_ISO_CHILD", PROCESS_MODULES);
}
