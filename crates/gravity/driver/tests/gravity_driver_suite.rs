//! gravity_driver's integration tests as ONE test binary: one module `t_<stem>` per file, as lowerv4_suite does for
//! lowerv4's tests. As one binary per file, every edit under the package or a crate it uses compiled and linked each of
//! them again on its own. Now these are one link.
//! ct (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`, so ct keys are the same as with one binary per file.
//! Run one file with `cargo test -p gravity_driver --test gravity_driver_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "arms_feeders.rs"]
mod t_arms_feeders;
#[path = "arms_owner_pin.rs"]
mod t_arms_owner_pin;
#[path = "budget.rs"]
mod t_budget;
#[path = "c1_cache_floor.rs"]
mod t_c1_cache_floor;
#[path = "c1_floor_hold.rs"]
mod t_c1_floor_hold;
#[path = "c9_stopped_call.rs"]
mod t_c9_stopped_call;
#[path = "claim_order.rs"]
mod t_claim_order;
#[path = "claim_panic.rs"]
mod t_claim_panic;
#[path = "cost_machine.rs"]
mod t_cost_machine;
#[path = "d1339_rerun_pins.rs"]
mod t_d1339_rerun_pins;
#[path = "d1706_bind_provenance.rs"]
mod t_d1706_bind_provenance;
#[path = "d1707_claim_binding.rs"]
mod t_d1707_claim_binding;
#[path = "d1712_worker_grow.rs"]
mod t_d1712_worker_grow;
#[path = "d1713_leader_grow.rs"]
mod t_d1713_leader_grow;
#[path = "d1876_nested_out_rows.rs"]
mod t_d1876_nested_out_rows;
#[path = "d2224_ended_sites.rs"]
mod t_d2224_ended_sites;
#[path = "d2378_nested_claim.rs"]
mod t_d2378_nested_claim;
#[path = "d314_unwind.rs"]
mod t_d314_unwind;
#[path = "d3215_worker_floor.rs"]
mod t_d3215_worker_floor;
#[path = "d3244_parked_pull_window.rs"]
mod t_d3244_parked_pull_window;
#[path = "d327_wide_carry.rs"]
mod t_d327_wide_carry;
#[path = "d3294_consumed_not_live.rs"]
mod t_d3294_consumed_not_live;
#[path = "d365_estimate.rs"]
mod t_d365_estimate;
#[path = "d3957_refused_image.rs"]
mod t_d3957_refused_image;
#[path = "d4030_worker_claim_abort.rs"]
mod t_d4030_worker_claim_abort;
#[path = "d4101_nested_fed_hold.rs"]
mod t_d4101_nested_fed_hold;
#[path = "d4800_lazy_build_raises.rs"]
mod t_d4800_lazy_build_raises;
#[path = "d699_recheck_push.rs"]
mod t_d699_recheck_push;
#[path = "early_stop.rs"]
mod t_early_stop;
#[path = "entry.rs"]
mod t_entry;
#[path = "exactsize_b1a_grow_exact.rs"]
mod t_exactsize_b1a_grow_exact;
#[path = "held_sites.rs"]
mod t_held_sites;
#[path = "hostcall.rs"]
mod t_hostcall;
#[path = "identity.rs"]
mod t_identity;
#[path = "l8_section.rs"]
mod t_l8_section;
#[path = "multilock.rs"]
mod t_multilock;
#[path = "park_total.rs"]
mod t_park_total;
#[path = "partition_cap.rs"]
mod t_partition_cap;
#[path = "pull.rs"]
mod t_pull;
#[path = "pull_width.rs"]
mod t_pull_width;
#[path = "recheck.rs"]
mod t_recheck;
#[path = "registered.rs"]
mod t_registered;
#[path = "revoke_poll_unbound.rs"]
mod t_revoke_poll_unbound;
#[path = "site_rows_fold.rs"]
mod t_site_rows_fold;
#[path = "t1_destage.rs"]
mod t_t1_destage;
#[path = "tier0.rs"]
mod t_tier0;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("GRAVITY_DRIVER_ISO_CHILD").is_some() {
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
    "arms_feeders",
    "arms_owner_pin",
    "budget",
    "c1_cache_floor",
    "c1_floor_hold",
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
            .env("GRAVITY_DRIVER_ISO_CHILD", "1")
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
