//! gravity_exec's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_exec --test gravity_exec_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "admit_entry_d1216_serve_size.rs"]
mod t_admit_entry_d1216_serve_size;
#[path = "admit_entry_handles.rs"]
mod t_admit_entry_handles;
#[path = "admit_memo.rs"]
mod t_admit_memo;
#[path = "admit_regen.rs"]
mod t_admit_regen;
#[path = "admit_runner.rs"]
mod t_admit_runner;
#[path = "agg_d271_plain_budget.rs"]
mod t_agg_d271_plain_budget;
#[path = "d366_drain.rs"]
mod t_d366_drain;
#[path = "d377_drain_tail.rs"]
mod t_d377_drain_tail;
#[path = "d379_claim_poll.rs"]
mod t_d379_claim_poll;
#[path = "entry_routes_every_handle_seam.rs"]
mod t_entry_routes_every_handle_seam;
#[path = "hashjoin_d262_spill_steps.rs"]
mod t_hashjoin_d262_spill_steps;
#[path = "inputs_front_d1103_mod.rs"]
mod t_inputs_front_d1103_mod;
#[path = "inputs_front_d644.rs"]
mod t_inputs_front_d644;
#[path = "inputs_front_div_by_const.rs"]
mod t_inputs_front_div_by_const;
#[path = "inputs_front_e2_textpos.rs"]
mod t_inputs_front_e2_textpos;
#[path = "inputs_front_lit_guard.rs"]
mod t_inputs_front_lit_guard;
#[path = "inputs_front_nest_params.rs"]
mod t_inputs_front_nest_params;
#[path = "inputs_front_uniq.rs"]
mod t_inputs_front_uniq;
#[path = "owner_fold_jit.rs"]
mod t_owner_fold_jit;
#[path = "rearm_e2_lives_answers.rs"]
mod t_rearm_e2_lives_answers;
#[path = "registered.rs"]
mod t_registered;
#[path = "srf_m5_srf_acl.rs"]
mod t_srf_m5_srf_acl;
#[path = "table_d597_domain_miss.rs"]
mod t_table_d597_domain_miss;
#[path = "table_owner.rs"]
mod t_table_owner;
#[path = "table_owner_dense.rs"]
mod t_table_owner_dense;
#[path = "table_owner_key_check.rs"]
mod t_table_owner_key_check;
#[path = "table_owner_observe_key.rs"]
mod t_table_owner_observe_key;

#[path = "admit_plan_key.rs"]
mod t_admit_plan_key;
#[path = "admit_reentry.rs"]
mod t_admit_reentry;
#[path = "d2373_session_end_order.rs"]
mod t_d2373_session_end_order;
#[path = "d4402_canceled_admission.rs"]
mod t_d4402_canceled_admission;
#[path = "d4414_canceled_small_admission.rs"]
mod t_d4414_canceled_small_admission;
#[path = "d656_crash_exit_arena.rs"]
mod t_d656_crash_exit_arena;
#[path = "inputs_alias_tables.rs"]
mod t_inputs_alias_tables;
#[path = "inputs_front_census.rs"]
mod t_inputs_front_census;
#[path = "inputs_front_session_charge.rs"]
mod t_inputs_front_session_charge;
#[path = "invalidate_seams.rs"]
mod t_invalidate_seams;
#[path = "nr3_owner_named.rs"]
mod t_nr3_owner_named;
#[path = "owner_fold_registry.rs"]
mod t_owner_fold_registry;
#[path = "srf_d1217_sqlfn_store.rs"]
mod t_srf_d1217_sqlfn_store;
#[path = "table_owner_floor.rs"]
mod t_table_owner_floor;
#[path = "table_owner_leader.rs"]
mod t_table_owner_leader;
#[path = "table_owner_past_grant.rs"]
mod t_table_owner_past_grant;
#[path = "table_owner_pin_free.rs"]
mod t_table_owner_pin_free;
#[path = "table_owner_wall.rs"]
mod t_table_owner_wall;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("GRAVITY_EXEC_ISO_CHILD").is_some() {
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
    "admit_plan_key",
    "admit_reentry",
    "d2373_session_end_order",
    "d4402_canceled_admission",
    "d4414_canceled_small_admission",
    "d656_crash_exit_arena",
    "inputs_alias_tables",
    "inputs_front_census",
    "inputs_front_session_charge",
    "invalidate_seams",
    "nr3_owner_named",
    "owner_fold_registry",
    "srf_d1217_sqlfn_store",
    "table_owner_floor",
    "table_owner_leader",
    "table_owner_past_grant",
    "table_owner_pin_free",
    "table_owner_wall",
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
            .env("GRAVITY_EXEC_ISO_CHILD", "1")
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
