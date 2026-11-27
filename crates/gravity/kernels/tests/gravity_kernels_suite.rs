//! gravity_kernels's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_kernels --test gravity_kernels_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "agg_bypass_route.rs"]
mod t_agg_bypass_route;
#[path = "agg_cand25_shared_prefix.rs"]
mod t_agg_cand25_shared_prefix;
#[path = "agg_dense_refold.rs"]
mod t_agg_dense_refold;
#[path = "agg_est_load.rs"]
mod t_agg_est_load;
#[path = "agg_fold.rs"]
mod t_agg_fold;
#[path = "agg_m6_agg_home.rs"]
mod t_agg_m6_agg_home;
#[path = "agg_merge_runs.rs"]
mod t_agg_merge_runs;
#[path = "agg_v4_m1.rs"]
mod t_agg_v4_m1;
#[path = "core_d1328_stash_room.rs"]
mod t_core_d1328_stash_room;
#[path = "core_d1340_table_lane.rs"]
mod t_core_d1340_table_lane;
#[path = "core_d1392_image_arena.rs"]
mod t_core_d1392_image_arena;
#[path = "core_d1705_advance_site.rs"]
mod t_core_d1705_advance_site;
#[path = "core_d344_render_error.rs"]
mod t_core_d344_render_error;
#[path = "core_d371_t1_bytes.rs"]
mod t_core_d371_t1_bytes;
#[path = "core_setop_reserved_open.rs"]
mod t_core_setop_reserved_open;
#[path = "core_v4r173_floor_prune.rs"]
mod t_core_v4r173_floor_prune;
#[path = "d2894_floor_t1_commit_first.rs"]
mod t_d2894_floor_t1_commit_first;
#[path = "d2992_zone_cross.rs"]
mod t_d2992_zone_cross;
#[path = "d3027_heads_side_tables.rs"]
mod t_d3027_heads_side_tables;
#[path = "dict_v4_m1_front.rs"]
mod t_dict_v4_m1_front;
#[path = "dict_v4_m3_light.rs"]
mod t_dict_v4_m3_light;
#[path = "group_v4_distinct_window.rs"]
mod t_group_v4_distinct_window;
#[path = "numeric_key_ties.rs"]
mod t_numeric_key_ties;
#[path = "registered.rs"]
mod t_registered;
#[path = "sort_d1494_merge_order.rs"]
mod t_sort_d1494_merge_order;
#[path = "sort_d3141_numeric_sum_words.rs"]
mod t_sort_d3141_numeric_sum_words;
#[path = "sort_d3644_work_blocks.rs"]
mod t_sort_d3644_work_blocks;
#[path = "sort_d364_text_sort_null.rs"]
mod t_sort_d364_text_sort_null;
#[path = "sort_d4411_seal_polls.rs"]
mod t_sort_d4411_seal_polls;
#[path = "sort_d443_count_null_sort.rs"]
mod t_sort_d443_count_null_sort;
#[path = "sort_d456_null_bit_after_text.rs"]
mod t_sort_d456_null_bit_after_text;
#[path = "sort_d466_unsigned_key.rs"]
mod t_sort_d466_unsigned_key;
#[path = "sort_desc_wide_sort.rs"]
mod t_sort_desc_wide_sort;
#[path = "sort_float_words.rs"]
mod t_sort_float_words;
#[path = "sort_hosted_cmp.rs"]
mod t_sort_hosted_cmp;
#[path = "sort_six_keys.rs"]
mod t_sort_six_keys;
#[path = "sort_topn_parthaving_count_slot.rs"]
mod t_sort_topn_parthaving_count_slot;
#[path = "sort_v4_m3.rs"]
mod t_sort_v4_m3;
#[path = "sort_v4_m3_cut.rs"]
mod t_sort_v4_m3_cut;
#[path = "sort_v4r190_decorated_sort.rs"]
mod t_sort_v4r190_decorated_sort;
#[path = "sort_var_keys16.rs"]
mod t_sort_var_keys16;
#[path = "sort_var_keys_far.rs"]
mod t_sort_var_keys_far;

#[path = "agg_cand25_head_coll.rs"]
mod t_agg_cand25_head_coll;
#[path = "core_d1293_compare_error.rs"]
mod t_core_d1293_compare_error;
#[path = "core_fp_strength.rs"]
mod t_core_fp_strength;
#[path = "core_v4r16_guard.rs"]
mod t_core_v4r16_guard;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("GRAVITY_KERNELS_ISO_CHILD").is_some() {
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
    "agg_cand25_head_coll",
    "core_d1293_compare_error",
    "core_fp_strength",
    "core_v4r16_guard",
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
            .env("GRAVITY_KERNELS_ISO_CHILD", "1")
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
