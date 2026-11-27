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

#[path = "arena_reserve.rs"]
mod t_arena_reserve;
#[path = "c11_ladder_thread.rs"]
mod t_c11_ladder_thread;
#[path = "c11_pool_release.rs"]
mod t_c11_pool_release;
#[path = "c13_region_exact_charge.rs"]
mod t_c13_region_exact_charge;
#[path = "c8_3c_drawn_byte_counts_once.rs"]
mod t_c8_3c_drawn_byte_counts_once;
#[path = "c8_3c_victim_reads_committed.rs"]
mod t_c8_3c_victim_reads_committed;
#[path = "c8_parked_set_arenas.rs"]
mod t_c8_parked_set_arenas;
#[path = "c9_stopped_call_host.rs"]
mod t_c9_stopped_call_host;
#[path = "concurrent_grants.rs"]
mod t_concurrent_grants;
#[path = "d1431_rerun_consumed.rs"]
mod t_d1431_rerun_consumed;
#[path = "d1493_run_chain.rs"]
mod t_d1493_run_chain;
#[path = "d1507_released.rs"]
mod t_d1507_released;
#[path = "d1699_depot_evict.rs"]
mod t_d1699_depot_evict;
#[path = "d1700_lazy_member.rs"]
mod t_d1700_lazy_member;
#[path = "d1704_region_align.rs"]
mod t_d1704_region_align;
#[path = "d1719_stored_io.rs"]
mod t_d1719_stored_io;
#[path = "d275_past_g.rs"]
mod t_d275_past_g;
#[path = "d285_slot_past_g.rs"]
mod t_d285_slot_past_g;
#[path = "d2869_depot_cap_lru.rs"]
mod t_d2869_depot_cap_lru;
#[path = "d2894_floor_grow.rs"]
mod t_d2894_floor_grow;
#[path = "d3074_depot_room.rs"]
mod t_d3074_depot_room;
#[path = "d3074_fit_charge.rs"]
mod t_d3074_fit_charge;
#[path = "d3127_governor_settle.rs"]
mod t_d3127_governor_settle;
#[path = "d3147_fair_share.rs"]
mod t_d3147_fair_share;
#[path = "d3213_depot_keys.rs"]
mod t_d3213_depot_keys;
#[path = "d3225_seen_arena_peak.rs"]
mod t_d3225_seen_arena_peak;
#[path = "d3239_lone_draw_no_wait.rs"]
mod t_d3239_lone_draw_no_wait;
#[path = "d3242_nested_alone.rs"]
mod t_d3242_nested_alone;
#[path = "d3254_slot_sets_past_pool.rs"]
mod t_d3254_slot_sets_past_pool;
#[path = "d3254_trim_need.rs"]
mod t_d3254_trim_need;
#[path = "d3258_unwind_w.rs"]
mod t_d3258_unwind_w;
#[path = "d3412_owner_raise.rs"]
mod t_d3412_owner_raise;
#[path = "d369_depot_fit.rs"]
mod t_d369_depot_fit;
#[path = "d3910_idle_cursor_no_wait.rs"]
mod t_d3910_idle_cursor_no_wait;
#[path = "d3910_suspend_lend.rs"]
mod t_d3910_suspend_lend;

#[path = "d3974_run_fences.rs"]
mod t_d3974_run_fences;
#[path = "d3982_worker_pool_fraction.rs"]
mod t_d3982_worker_pool_fraction;
#[path = "d3991_small_start.rs"]
mod t_d3991_small_start;
#[path = "d3992_backstop_reclaims.rs"]
mod t_d3992_backstop_reclaims;
#[path = "d3999_kept_cursors.rs"]
mod t_d3999_kept_cursors;
#[path = "d4043_trim_no_raise.rs"]
mod t_d4043_trim_no_raise;
#[path = "d4043_worker_purse.rs"]
mod t_d4043_worker_purse;
#[path = "d405_depot_lru.rs"]
mod t_d405_depot_lru;
#[path = "d4168_spool_past_grant.rs"]
mod t_d4168_spool_past_grant;
#[path = "d4170_no_owner_phase.rs"]
mod t_d4170_no_owner_phase;
#[path = "d4235_take_wait_cancel.rs"]
mod t_d4235_take_wait_cancel;
#[path = "d4298_ladder_tail.rs"]
mod t_d4298_ladder_tail;
#[path = "d4305_temp_file_error.rs"]
mod t_d4305_temp_file_error;
#[path = "d4306_cancel_scratch.rs"]
mod t_d4306_cancel_scratch;
#[path = "d4324_ladder_gate.rs"]
mod t_d4324_ladder_gate;
#[path = "d4353_protected_floor.rs"]
mod t_d4353_protected_floor;
#[path = "d4373_worker_grown_charged.rs"]
mod t_d4373_worker_grown_charged;
#[path = "d4398_ladder_pass_skips_a_held_cache.rs"]
mod t_d4398_ladder_pass_skips_a_held_cache;
#[path = "d4403_small_buffer.rs"]
mod t_d4403_small_buffer;
#[path = "d4403_tiny_draws.rs"]
mod t_d4403_tiny_draws;
#[path = "d4425_reload_no_wait.rs"]
mod t_d4425_reload_no_wait;
#[path = "d4439_draw_wait_cap.rs"]
mod t_d4439_draw_wait_cap;
#[path = "d4439_temp_map_resident.rs"]
mod t_d4439_temp_map_resident;
#[path = "d4518_boxed_set_arenas.rs"]
mod t_d4518_boxed_set_arenas;
#[path = "d4587_depot_count_clear_race.rs"]
mod t_d4587_depot_count_clear_race;
#[path = "d4587_depot_count_put_take_trim.rs"]
mod t_d4587_depot_count_put_take_trim;
#[path = "d4630_bind_at_claim.rs"]
mod t_d4630_bind_at_claim;
#[path = "d4725_serial_skip.rs"]
mod t_d4725_serial_skip;
#[path = "d4768_removed_sets.rs"]
mod t_d4768_removed_sets;
#[path = "d4795_past_g_given_back.rs"]
mod t_d4795_past_g_given_back;
#[path = "d4920_in_list_sets.rs"]
mod t_d4920_in_list_sets;
#[path = "d559_arms_slot_reuse.rs"]
mod t_d559_arms_slot_reuse;
#[path = "d601_park_slot.rs"]
mod t_d601_park_slot;
#[path = "d622_overdraw.rs"]
mod t_d622_overdraw;
#[path = "debt_refused.rs"]
mod t_debt_refused;

#[path = "exact_draw_statement_cap.rs"]
mod t_exact_draw_statement_cap;
#[path = "free_schedule.rs"]
mod t_free_schedule;
#[path = "grant_pool.rs"]
mod t_grant_pool;
#[path = "grow_mode.rs"]
mod t_grow_mode;
#[path = "held_error.rs"]
mod t_held_error;
#[path = "ladderview_stats.rs"]
mod t_ladderview_stats;
#[path = "ledger2_arena_chunk.rs"]
mod t_ledger2_arena_chunk;
#[path = "ledger2_slot_owner.rs"]
mod t_ledger2_slot_owner;
#[path = "ledger_default.rs"]
mod t_ledger_default;
#[path = "ledger_s0.rs"]
mod t_ledger_s0;
#[path = "narrow_section_shares.rs"]
mod t_narrow_section_shares;
#[path = "new53_hand_off.rs"]
mod t_new53_hand_off;
#[path = "nr3_pin_named.rs"]
mod t_nr3_pin_named;
#[path = "nr3_pin_raised.rs"]
mod t_nr3_pin_raised;
#[path = "one_divisor.rs"]
mod t_one_divisor;
#[path = "park_index.rs"]
mod t_park_index;
#[path = "pulled.rs"]
mod t_pulled;
#[path = "rearm_d3196_warm_sections.rs"]
mod t_rearm_d3196_warm_sections;
#[path = "reclaim_order_over_setting.rs"]
mod t_reclaim_order_over_setting;
#[path = "region_grow.rs"]
mod t_region_grow;
#[path = "rerun.rs"]
mod t_rerun;
#[path = "rerun_kept_footprint.rs"]
mod t_rerun_kept_footprint;
#[path = "revoke_debt_homes.rs"]
mod t_revoke_debt_homes;
#[path = "sort_runs.rs"]
mod t_sort_runs;
#[path = "spill_race.rs"]
mod t_spill_race;
#[path = "step11_gate_now.rs"]
mod t_step11_gate_now;
#[path = "step11_wake.rs"]
mod t_step11_wake;
#[path = "timeout_d3214_stall_progress.rs"]
mod t_timeout_d3214_stall_progress;
#[path = "unadmitted_draws.rs"]
mod t_unadmitted_draws;
#[path = "unadmitted_strict.rs"]
mod t_unadmitted_strict;
#[path = "wave2_own_owner.rs"]
mod t_wave2_own_owner;
#[path = "wave2_owner_handles.rs"]
mod t_wave2_owner_handles;
#[path = "work_mem_ceiling.rs"]
mod t_work_mem_ceiling;
#[path = "worker_arena.rs"]
mod t_worker_arena;
#[path = "worker_images.rs"]
mod t_worker_images;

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
    "arena_reserve",
    "arms_feeders",
    "arms_owner_pin",
    "budget",
    "c11_ladder_thread",
    "c11_pool_release",
    "c13_region_exact_charge",
    "c1_cache_floor",
    "c1_floor_hold",
    "c8_3c_drawn_byte_counts_once",
    "c8_3c_victim_reads_committed",
    "c8_parked_set_arenas",
    "c9_stopped_call_host",
    "concurrent_grants",
    "d1431_rerun_consumed",
    "d1493_run_chain",
    "d1507_released",
    "d1699_depot_evict",
    "d1700_lazy_member",
    "d1704_region_align",
    "d1719_stored_io",
    "d275_past_g",
    "d285_slot_past_g",
    "d2869_depot_cap_lru",
    "d2894_floor_grow",
    "d3074_depot_room",
    "d3074_fit_charge",
    "d3127_governor_settle",
    "d3147_fair_share",
    "d3213_depot_keys",
    "d3225_seen_arena_peak",
    "d3239_lone_draw_no_wait",
    "d3242_nested_alone",
    "d3254_slot_sets_past_pool",
    "d3254_trim_need",
    "d3258_unwind_w",
    "d3412_owner_raise",
    "d369_depot_fit",
    "d3910_idle_cursor_no_wait",
    "d3910_suspend_lend",
    "d3974_run_fences",
    "d3982_worker_pool_fraction",
    "d3991_small_start",
    "d3992_backstop_reclaims",
    "d3999_kept_cursors",
    "d4043_trim_no_raise",
    "d4043_worker_purse",
    "d405_depot_lru",
    "d4168_spool_past_grant",
    "d4170_no_owner_phase",
    "d4235_take_wait_cancel",
    "d4298_ladder_tail",
    "d4305_temp_file_error",
    "d4306_cancel_scratch",
    "d4324_ladder_gate",
    "d4353_protected_floor",
    "d4373_worker_grown_charged",
    "d4398_ladder_pass_skips_a_held_cache",
    "d4403_small_buffer",
    "d4403_tiny_draws",
    "d4425_reload_no_wait",
    "d4439_draw_wait_cap",
    "d4439_temp_map_resident",
    "d4518_boxed_set_arenas",
    "d4587_depot_count_clear_race",
    "d4587_depot_count_put_take_trim",
    "d4630_bind_at_claim",
    "d4725_serial_skip",
    "d4768_removed_sets",
    "d4795_past_g_given_back",
    "d4920_in_list_sets",
    "d559_arms_slot_reuse",
    "d601_park_slot",
    "d622_overdraw",
    "debt_refused",
    "exact_draw_statement_cap",
    "free_schedule",
    "grant_pool",
    "grow_mode",
    "held_error",
    "ladderview_stats",
    "ledger2_arena_chunk",
    "ledger2_slot_owner",
    "ledger_default",
    "ledger_s0",
    "narrow_section_shares",
    "new53_hand_off",
    "nr3_pin_named",
    "nr3_pin_raised",
    "one_divisor",
    "park_index",
    "pulled",
    "rearm_d3196_warm_sections",
    "reclaim_order_over_setting",
    "region_grow",
    "rerun",
    "rerun_kept_footprint",
    "revoke_debt_homes",
    "sort_runs",
    "spill_race",
    "step11_gate_now",
    "step11_wake",
    "timeout_d3214_stall_progress",
    "unadmitted_draws",
    "unadmitted_strict",
    "wave2_own_owner",
    "wave2_owner_handles",
    "work_mem_ceiling",
    "worker_arena",
    "worker_images",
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
