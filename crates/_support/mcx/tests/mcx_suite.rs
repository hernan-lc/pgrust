//! mcx's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p mcx --test mcx_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "local_pool_churn.rs"]
mod t_local_pool_churn;
#[path = "moved_context.rs"]
mod t_moved_context;
#[path = "plan_helpers.rs"]
mod t_plan_helpers;
#[path = "registered.rs"]
mod t_registered;

#[path = "block_source.rs"]
mod t_block_source;
#[path = "block_source_no_keepers.rs"]
mod t_block_source_no_keepers;
#[path = "c8_mapped_block_owner.rs"]
mod t_c8_mapped_block_owner;
#[path = "d3992_backstop_ranks_resident.rs"]
mod t_d3992_backstop_ranks_resident;
#[path = "d3999_backstop_ranks_parts.rs"]
mod t_d3999_backstop_ranks_parts;
#[path = "d4023_backstop_waits_for_landing.rs"]
mod t_d4023_backstop_waits_for_landing;
#[path = "d4029_no_victim_view.rs"]
mod t_d4029_no_victim_view;
#[path = "d4035_backstop_ranks_a_drifted_row_by_its_charge.rs"]
mod t_d4035_backstop_ranks_a_drifted_row_by_its_charge;
#[path = "d4059_backstop_reads_a_filled_region.rs"]
mod t_d4059_backstop_reads_a_filled_region;
#[path = "d4395_decisions_read_measured.rs"]
mod t_d4395_decisions_read_measured;
#[path = "d4795_cache_giveback.rs"]
mod t_d4795_cache_giveback;
#[path = "d4812_block_gate.rs"]
mod t_d4812_block_gate;
#[path = "d4812_cancel_reads_no_residency.rs"]
mod t_d4812_cancel_reads_no_residency;
#[path = "d4812_stale_pick_before_the_residency_read.rs"]
mod t_d4812_stale_pick_before_the_residency_read;
#[path = "d4812_the_pick_is_not_stale_against_itself.rs"]
mod t_d4812_the_pick_is_not_stale_against_itself;
#[path = "growth_shelf.rs"]
mod t_growth_shelf;
#[path = "ledger2_context_owner.rs"]
mod t_ledger2_context_owner;
#[path = "ledger2_r6_ranks_by_the_owner_tree.rs"]
mod t_ledger2_r6_ranks_by_the_owner_tree;
#[path = "local_pool_kill_knob.rs"]
mod t_local_pool_kill_knob;
#[path = "parked_keepers.rs"]
mod t_parked_keepers;
#[path = "pool_source.rs"]
mod t_pool_source;
#[path = "small_keeper_freelist.rs"]
mod t_small_keeper_freelist;
#[path = "unobserved_root.rs"]
mod t_unobserved_root;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("MCX_ISO_CHILD").is_some() {
        return true;
    }
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if matches!(
            arg.as_str(),
            "--test-threads" | "--format" | "--color" | "--logfile"
        ) {
            args.next();
        } else if !arg.starts_with('-') {
            return true;
        }
    }
    false
}

const PROCESS_MODULES: &[&str] = &[
    "block_source",
    "block_source_no_keepers",
    "c8_mapped_block_owner",
    "d3992_backstop_ranks_resident",
    "d3999_backstop_ranks_parts",
    "d4023_backstop_waits_for_landing",
    "d4029_no_victim_view",
    "d4035_backstop_ranks_a_drifted_row_by_its_charge",
    "d4059_backstop_reads_a_filled_region",
    "d4395_decisions_read_measured",
    "d4795_cache_giveback",
    "d4812_block_gate",
    "d4812_cancel_reads_no_residency",
    "d4812_stale_pick_before_the_residency_read",
    "d4812_the_pick_is_not_stale_against_itself",
    "growth_shelf",
    "ledger2_context_owner",
    "ledger2_r6_ranks_by_the_owner_tree",
    "local_pool_kill_knob",
    "parked_keepers",
    "pool_source",
    "small_keeper_freelist",
    "unobserved_root",
];

#[test]
fn process_isolated_modules() {
    let exe = std::env::current_exe().expect("current test executable");
    let mut failed = Vec::new();
    for stem in PROCESS_MODULES {
        let filter = format!("t_{stem}::");
        let out = std::process::Command::new(&exe)
            .arg(&filter)
            .arg("--test-threads=1")
            .env("CARGO_MANIFEST_DIR", env!("CARGO_MANIFEST_DIR"))
            .env("MCX_ISO_CHILD", "1")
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
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
