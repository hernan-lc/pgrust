//! gravity_hosts's integration tests as ONE test binary: one module `t_<stem>` per file, as lowerv4_suite does for
//! lowerv4's tests. As one binary per file, every edit under the package or a crate it uses compiled and linked each of
//! them again on its own. Now these are one link.
//! ct (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`, so ct keys are the same as with one binary per file.
//! Run one file with `cargo test -p gravity_hosts --test gravity_hosts_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "agg_d580_bracket.rs"]
mod t_agg_d580_bracket;
#[path = "agg_v4_m1.rs"]
mod t_agg_v4_m1;
#[path = "core_d1507_release.rs"]
mod t_core_d1507_release;
#[path = "cost_pgrc_granule.rs"]
mod t_cost_pgrc_granule;
#[path = "dict_code_sparse.rs"]
mod t_dict_code_sparse;
#[path = "group_distinct_fold.rs"]
mod t_group_distinct_fold;
#[path = "group_distinct_fold_order.rs"]
mod t_group_distinct_fold_order;
#[path = "registered.rs"]
mod t_registered;
#[path = "scan_pgrc_answered_whole.rs"]
mod t_scan_pgrc_answered_whole;
#[path = "scan_pgrc_granule_late.rs"]
mod t_scan_pgrc_granule_late;
#[path = "scan_pgrc_merged.rs"]
mod t_scan_pgrc_merged;
#[path = "scan_pgrc_sel_exact_window.rs"]
mod t_scan_pgrc_sel_exact_window;

#[path = "c11_memory_settings.rs"]
mod t_c11_memory_settings;
#[path = "core_cachepolicy_tinylfu.rs"]
mod t_core_cachepolicy_tinylfu;
#[path = "core_cvdict_row_codes_owner.rs"]
mod t_core_cvdict_row_codes_owner;
#[path = "core_d263_scratch.rs"]
mod t_core_d263_scratch;
#[path = "core_d3994_parked_evict.rs"]
mod t_core_d3994_parked_evict;
#[path = "core_d3994_parked_floor.rs"]
mod t_core_d3994_parked_floor;
#[path = "core_d3994_rebind_owner.rs"]
mod t_core_d3994_rebind_owner;
#[path = "core_d3994_release_short.rs"]
mod t_core_d3994_release_short;
#[path = "core_d4315_deferred_floor.rs"]
mod t_core_d4315_deferred_floor;
#[path = "core_d4315_unpin_behind.rs"]
mod t_core_d4315_unpin_behind;
#[path = "core_d4315_walk_unpin.rs"]
mod t_core_d4315_walk_unpin;
#[path = "core_d4329_dict_build_gate.rs"]
mod t_core_d4329_dict_build_gate;
#[path = "core_d4347_walks_read_once.rs"]
mod t_core_d4347_walks_read_once;
#[path = "core_d4410_released_dicts_free.rs"]
mod t_core_d4410_released_dicts_free;
#[path = "core_d4464_parked_scratch.rs"]
mod t_core_d4464_parked_scratch;
#[path = "core_d4464_scratch_owner.rs"]
mod t_core_d4464_scratch_owner;
#[path = "core_d4482_list_faces.rs"]
mod t_core_d4482_list_faces;
#[path = "core_d4504_faces_trim.rs"]
mod t_core_d4504_faces_trim;
#[path = "core_d4732_row_codes_flight.rs"]
mod t_core_d4732_row_codes_flight;
#[path = "core_loadgate_evicts_before_growing.rs"]
mod t_core_loadgate_evicts_before_growing;
#[path = "core_m4_park.rs"]
mod t_core_m4_park;
#[path = "core_park_salt.rs"]
mod t_core_park_salt;
#[path = "core_perms.rs"]
mod t_core_perms;
#[path = "d2939_epq_read_one_block.rs"]
mod t_d2939_epq_read_one_block;
#[path = "d4152_build_pool_given_pages.rs"]
mod t_d4152_build_pool_given_pages;
#[path = "d4278_resident_table_takes_its_buffer_back.rs"]
mod t_d4278_resident_table_takes_its_buffer_back;
#[path = "d4554_kept_decay.rs"]
mod t_d4554_kept_decay;
#[path = "d4554_kept_parked.rs"]
mod t_d4554_kept_parked;
#[path = "d4665_kept_defaults.rs"]
mod t_d4665_kept_defaults;
#[path = "d4681_claim_bind_owner.rs"]
mod t_d4681_claim_bind_owner;
#[path = "d4709_claim_stats_fold.rs"]
mod t_d4709_claim_stats_fold;
#[path = "d4709_fetch_depot_accounts.rs"]
mod t_d4709_fetch_depot_accounts;

#[path = "d4802_trim_real_frees.rs"]
mod t_d4802_trim_real_frees;
#[path = "dict_cond_table_switch.rs"]
mod t_dict_cond_table_switch;
#[path = "dict_d767_bpchar_fp.rs"]
mod t_dict_d767_bpchar_fp;
#[path = "dict_derived_fingerprint.rs"]
mod t_dict_derived_fingerprint;
#[path = "dict_lowerv2_fp128_cache.rs"]
mod t_dict_lowerv2_fp128_cache;
#[path = "dict_r1b_reuse.rs"]
mod t_dict_r1b_reuse;
#[path = "facts_d860_relcache_tls.rs"]
mod t_facts_d860_relcache_tls;
#[path = "facts_index_opc.rs"]
mod t_facts_index_opc;
#[path = "facts_range.rs"]
mod t_facts_range;
#[path = "lockrows_lock.rs"]
mod t_lockrows_lock;
#[path = "modifytable_trigger.rs"]
mod t_modifytable_trigger;
#[path = "modifytable_write.rs"]
mod t_modifytable_write;
#[path = "pins_fp_table_scan_holds.rs"]
mod t_pins_fp_table_scan_holds;
#[path = "pool_build_buffers.rs"]
mod t_pool_build_buffers;
#[path = "scan_device_probe.rs"]
mod t_scan_device_probe;
#[path = "scan_device_probe_lazy.rs"]
mod t_scan_device_probe_lazy;
#[path = "scan_heap_source.rs"]
mod t_scan_heap_source;
#[path = "scan_pglfast_c5_bitmap_park.rs"]
mod t_scan_pglfast_c5_bitmap_park;
#[path = "scan_pgrc_cond_counts_heap.rs"]
mod t_scan_pgrc_cond_counts_heap;
#[path = "scan_pgrc_granule_census.rs"]
mod t_scan_pgrc_granule_census;
#[path = "scan_pgrc_granule_inplace.rs"]
mod t_scan_pgrc_granule_inplace;
#[path = "scan_pgrc_granule_packed.rs"]
mod t_scan_pgrc_granule_packed;
#[path = "scan_pgrc_granule_shred_codes.rs"]
mod t_scan_pgrc_granule_shred_codes;
#[path = "scan_pgrc_granule_verdicts.rs"]
mod t_scan_pgrc_granule_verdicts;
#[path = "scan_pgrc_prime_dirs.rs"]
mod t_scan_pgrc_prime_dirs;
#[path = "scan_pgrc_share_held.rs"]
mod t_scan_pgrc_share_held;
#[path = "scan_pgrc_unread_switch.rs"]
mod t_scan_pgrc_unread_switch;
#[path = "scan_v4_m2_bitmap.rs"]
mod t_scan_v4_m2_bitmap;
#[path = "scan_v4_m2_heap.rs"]
mod t_scan_v4_m2_heap;
#[path = "scan_v4_m2_index.rs"]
mod t_scan_v4_m2_index;
#[path = "scan_v4_m2_tid_sample.rs"]
mod t_scan_v4_m2_tid_sample;
#[path = "scan_v4_m2_tz.rs"]
mod t_scan_v4_m2_tz;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("GRAVITY_HOSTS_ISO_CHILD").is_some() {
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
    "c11_memory_settings",
    "core_cachepolicy_tinylfu",
    "core_cvdict_row_codes_owner",
    "core_d263_scratch",
    "core_d3994_parked_evict",
    "core_d3994_parked_floor",
    "core_d3994_rebind_owner",
    "core_d3994_release_short",
    "core_d4315_deferred_floor",
    "core_d4315_unpin_behind",
    "core_d4315_walk_unpin",
    "core_d4329_dict_build_gate",
    "core_d4347_walks_read_once",
    "core_d4410_released_dicts_free",
    "core_d4464_parked_scratch",
    "core_d4464_scratch_owner",
    "core_d4482_list_faces",
    "core_d4504_faces_trim",
    "core_d4732_row_codes_flight",
    "core_loadgate_evicts_before_growing",
    "core_m4_park",
    "core_park_salt",
    "core_perms",
    "d2939_epq_read_one_block",
    "d4152_build_pool_given_pages",
    "d4278_resident_table_takes_its_buffer_back",
    "d4554_kept_decay",
    "d4554_kept_parked",
    "d4665_kept_defaults",
    "d4681_claim_bind_owner",
    "d4709_claim_stats_fold",
    "d4709_fetch_depot_accounts",
    "d4802_trim_real_frees",
    "dict_cond_table_switch",
    "dict_d767_bpchar_fp",
    "dict_derived_fingerprint",
    "dict_lowerv2_fp128_cache",
    "dict_r1b_reuse",
    "facts_d860_relcache_tls",
    "facts_index_opc",
    "facts_range",
    "lockrows_lock",
    "modifytable_trigger",
    "modifytable_write",
    "pins_fp_table_scan_holds",
    "pool_build_buffers",
    "scan_device_probe",
    "scan_device_probe_lazy",
    "scan_heap_source",
    "scan_pglfast_c5_bitmap_park",
    "scan_pgrc_cond_counts_heap",
    "scan_pgrc_granule_census",
    "scan_pgrc_granule_inplace",
    "scan_pgrc_granule_packed",
    "scan_pgrc_granule_shred_codes",
    "scan_pgrc_granule_verdicts",
    "scan_pgrc_prime_dirs",
    "scan_pgrc_share_held",
    "scan_pgrc_unread_switch",
    "scan_v4_m2_bitmap",
    "scan_v4_m2_heap",
    "scan_v4_m2_index",
    "scan_v4_m2_tid_sample",
    "scan_v4_m2_tz",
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
            .env("GRAVITY_HOSTS_ISO_CHILD", "1")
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
