//! gravity_program's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_program --test gravity_program_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "arena.rs"]
mod t_arena;
#[path = "cost_fit.rs"]
mod t_cost_fit;
#[path = "d4047_past_join_rows.rs"]
mod t_d4047_past_join_rows;
#[path = "limitation_rows.rs"]
mod t_limitation_rows;
#[path = "lives.rs"]
mod t_lives;
#[path = "pipelines.rs"]
mod t_pipelines;
#[path = "registered.rs"]
mod t_registered;
#[path = "rep.rs"]
mod t_rep;

#[path = "cache.rs"]
mod t_cache;
#[path = "cache_shared.rs"]
mod t_cache_shared;
#[path = "later_descs_ledger.rs"]
mod t_later_descs_ledger;
#[path = "pool_arena.rs"]
mod t_pool_arena;

pub(crate) fn test_filter_present() -> bool {
    test_registry::test_filter_present("GRAVITY_PROGRAM_ISO_CHILD")
}

#[rustfmt::skip]
const PROCESS_MODULES: &[&str] = &[
    "cache",
    "cache_shared",
    "later_descs_ledger",
    "pool_arena",
];

#[test]
fn process_isolated_modules() {
    test_registry::assert_process_modules("GRAVITY_PROGRAM_ISO_CHILD", PROCESS_MODULES);
}
