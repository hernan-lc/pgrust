//! gravity_parallel's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_parallel --test gravity_parallel_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "d1702_unwind.rs"]
mod t_d1702_unwind;
#[path = "d1708_prerun_derive.rs"]
mod t_d1708_prerun_derive;
#[path = "d276_run_empty.rs"]
mod t_d276_run_empty;
#[path = "d292_unopened_finish.rs"]
mod t_d292_unopened_finish;
#[path = "d4033_partition_counts.rs"]
mod t_d4033_partition_counts;
#[path = "dag.rs"]
mod t_dag;
#[path = "error.rs"]
mod t_error;
#[path = "kfold.rs"]
mod t_kfold;
#[path = "kway.rs"]
mod t_kway;
#[path = "op14_defer.rs"]
mod t_op14_defer;
#[path = "registered.rs"]
mod t_registered;
#[path = "scan_count.rs"]
mod t_scan_count;
#[path = "stage.rs"]
mod t_stage;

#[path = "cancel.rs"]
mod t_cancel;
#[path = "claim_charge.rs"]
mod t_claim_charge;
#[path = "d1702_nested_frames.rs"]
mod t_d1702_nested_frames;
#[path = "d4054_build_run_spilled.rs"]
mod t_d4054_build_run_spilled;
#[path = "d4280_past_grant_zero_cancel.rs"]
mod t_d4280_past_grant_zero_cancel;
#[path = "distinct.rs"]
mod t_distinct;
#[path = "hashagg.rs"]
mod t_hashagg;
#[path = "hashjoin.rs"]
mod t_hashjoin;
#[path = "merge.rs"]
mod t_merge;
#[path = "placed.rs"]
mod t_placed;
#[path = "pulled_w8.rs"]
mod t_pulled_w8;
#[path = "sort.rs"]
mod t_sort;

pub(crate) fn test_filter_present() -> bool {
    test_registry::test_filter_present("GRAVITY_PARALLEL_ISO_CHILD")
}

const PROCESS_MODULES: &[&str] = &[
    "cancel",
    "claim_charge",
    "d1702_nested_frames",
    "d4054_build_run_spilled",
    "d4280_past_grant_zero_cancel",
    "distinct",
    "hashagg",
    "hashjoin",
    "merge",
    "placed",
    "pulled_w8",
    "sort",
];

#[test]
fn process_isolated_modules() {
    test_registry::assert_process_modules("GRAVITY_PARALLEL_ISO_CHILD", PROCESS_MODULES);
}
