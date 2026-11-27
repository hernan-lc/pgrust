//! gravity_expr's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_expr --test gravity_expr_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "byref.rs"]
mod t_byref;
#[path = "d4113_scratch_unwind.rs"]
mod t_d4113_scratch_unwind;
#[path = "hash_differential.rs"]
mod t_hash_differential;
#[path = "lint.rs"]
mod t_lint;
#[path = "registered.rs"]
mod t_registered;
#[path = "siphash.rs"]
mod t_siphash;
#[path = "umulh_backends.rs"]
mod t_umulh_backends;
#[path = "views_scratch.rs"]
mod t_views_scratch;

#[path = "agg.rs"]
mod t_agg;
#[path = "aggregate_gate.rs"]
mod t_aggregate_gate;
#[path = "compat.rs"]
mod t_compat;
#[path = "differential.rs"]
mod t_differential;
#[path = "emit.rs"]
mod t_emit;
#[path = "tail.rs"]
mod t_tail;

pub(crate) fn test_filter_present() -> bool {
    test_registry::test_filter_present("GRAVITY_EXPR_ISO_CHILD")
}

#[rustfmt::skip]
const PROCESS_MODULES: &[&str] = &[
    "agg",
    "aggregate_gate",
    "compat",
    "differential",
    "emit",
    "tail",
];

#[test]
fn process_isolated_modules() {
    test_registry::assert_process_modules("GRAVITY_EXPR_ISO_CHILD", PROCESS_MODULES);
}
