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
    if std::env::var_os("GRAVITY_FN_ISO_CHILD").is_some() {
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
    let exe = std::env::current_exe().expect("current test executable");
    let mut failed = Vec::new();
    for stem in PROCESS_MODULES {
        let filter = format!("t_{stem}::");
        let out = std::process::Command::new(&exe)
            .arg(&filter)
            .arg("--test-threads=1")
            .env("CARGO_MANIFEST_DIR", env!("CARGO_MANIFEST_DIR"))
            .env("GRAVITY_FN_ISO_CHILD", "1")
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
