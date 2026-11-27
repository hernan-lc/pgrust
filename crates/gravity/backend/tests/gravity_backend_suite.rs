//! gravity_backend's integration tests as ONE test binary: one module `t_<stem>` per file. ct
//! (scripts/gravity-v5/ct_par.py) runs this binary once per module, in its own process, with that module's exact
//! test names, and keys each result as the former target `<stem>`. Run one file with
//! `cargo test -p gravity_backend --test gravity_backend_suite t_<stem>::`.
//! Modules absent from PROCESS_MODULES share the unfiltered `cargo test` process and must pass beside the others. Modules
//! listed in PROCESS_MODULES need a fresh process: their test bodies return immediately in the unfiltered parent, and
//! process_isolated_modules reruns each of them here in a child process with its `t_<stem>::` filter. When ct already
//! supplies that filter, the same bodies execute directly in ct's one-process-per-module invocation. A file stays its
//! own [[test]] in Cargo.toml only when even that cannot work (its own crate root, a feature-gated target, or a custom
//! harness). tests/registered.rs checks that every test file is in exactly one of the places by these rules.
#[path = "conformance.rs"]
mod t_conformance;
#[path = "contain.rs"]
mod t_contain;
#[path = "d303.rs"]
mod t_d303;
#[path = "interp_pad.rs"]
mod t_interp_pad;
#[path = "registered.rs"]
mod t_registered;

#[path = "dump_knob.rs"]
mod t_dump_knob;
#[path = "interpreter_only.rs"]
mod t_interpreter_only;
#[path = "perfmap_knob.rs"]
mod t_perfmap_knob;
#[path = "tier0.rs"]
mod t_tier0;
#[path = "tier0_async.rs"]
mod t_tier0_async;
#[path = "tier0_stop.rs"]
mod t_tier0_stop;
#[path = "tier0_wait_interrupt.rs"]
mod t_tier0_wait_interrupt;

pub(crate) fn test_filter_present() -> bool {
    if std::env::var_os("GRAVITY_BACKEND_ISO_CHILD").is_some() {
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

#[rustfmt::skip]
const PROCESS_MODULES: &[&str] = &[
    "dump_knob",
    "interpreter_only",
    "perfmap_knob",
    "tier0",
    "tier0_async",
    "tier0_stop",
    "tier0_wait_interrupt",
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
            .env("GRAVITY_BACKEND_ISO_CHILD", "1")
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
