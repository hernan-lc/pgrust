//! Every integration test file of gravity_lowerv4 (crates/gravity/lowerv4/tests/*.rs and tests/*/main.rs, what cargo's
//! autotests would build) is in exactly one of three places: a shared module of the one test binary lowerv4_suite, a
//! process-isolated module of that same binary listed in its PROCESS_MODULES, or a [[test]] entry of this package's
//! Cargo.toml named <stem>. Every listed file exists. lowerv4 has autotests = false, so an unlisted file would never
//! compile or run. ct keys a module's tests as the former target <stem>, so the module name must be t_<stem>.
//!
//! Shared modules run in one process under plain `cargo test` and must pass beside one another. PROCESS_MODULES entries
//! need a fresh process: their test bodies return immediately in the unfiltered parent through
//! crate::test_filter_present(), and lowerv4_suite's process_isolated_modules test reruns every module in a child process
//! selected by its t_<stem>:: filter. ct already invokes modules with that filter, so ct keeps one process per module and
//! the same result keys. Even a PROCESS_MODULES file may not have a #[global_allocator] or re-run its own binary: those
//! still need their own [[test]] crate root.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// What makes a file unable to be any module of lowerv4_suite: it needs its own crate root.
const ROOT_ONLY: [&str; 2] = ["#[global_allocator]", "current_exe("];
/// Process-wide state that requires a process-isolated module rather than a shared module.
/// Matched in code lines (not `//` comments); a line with both `_seams::` and `::set(` is a direct seam set.
const PROCESS_STATE: [&str; 7] = [
    "pgtz::init_seams",
    "pgtz::set_session_timezone",
    "install_spill_factory",
    "fp::install(",
    "ir_pins",
    "interned()",
    "set_gate_stamps(",
];

/// Why `src` cannot share lowerv4_suite's unfiltered process, if it cannot.
fn standalone_reason(src: &str) -> Option<String> {
    if let Some(p) = ROOT_ONLY.iter().find(|p| src.contains(**p)) {
        return Some(format!("has `{p}`"));
    }
    for l in src.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
        if l.contains("_seams::") && l.contains("::set(") {
            return Some(format!("sets a process-wide seam: `{l}`"));
        }
        if let Some(p) = PROCESS_STATE.iter().find(|p| l.contains(**p)) {
            return Some(format!("has `{p}` (process-wide state)"));
        }
    }
    None
}

fn stem(file: &str) -> &str {
    file.strip_suffix("/main.rs")
        .or_else(|| file.strip_suffix(".rs"))
        .unwrap_or(file)
}

/// The stems listed in lowerv4_suite's PROCESS_MODULES array.
fn process_module_stems(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some((_, rest)) = text.split_once("const PROCESS_MODULES") else {
        return out;
    };
    let Some((array, _)) = rest.split_once("];") else {
        return out;
    };
    for line in array.lines().map(str::trim) {
        let line = line.strip_suffix(',').unwrap_or(line);
        if line.len() > 2 && line.starts_with('"') && line.ends_with('"') {
            out.insert(line[1..line.len() - 1].to_string());
        }
    }
    out
}

#[test]
fn every_lowerv4_test_file_is_registered() {
    // D793-b: the checkout under test, read at run time
    let me = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR unset: run under cargo test (D793-b)");
    let me = Path::new(&me);
    let dir = me.with_file_name("lowerv4").join("tests");
    let mut files = BTreeSet::new();
    for e in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_file() && name.ends_with(".rs") {
            files.insert(name);
        } else if p.is_dir() && p.join("main.rs").is_file() {
            files.insert(format!("{name}/main.rs"));
        }
    }
    let mut bad = Vec::new();

    // the [[test]] entries of lowerv4's files (file -> target name); the [lib] path (the rig) is not a test file
    let toml = std::fs::read_to_string(me.join("Cargo.toml")).unwrap();
    let (mut section, mut name) = ("", String::new());
    let mut standalone = BTreeMap::new();
    for l in toml.lines().map(str::trim) {
        if l.starts_with('[') {
            (section, name) = (l, String::new());
        } else if section == "[[test]]" {
            if let Some(n) = l
                .strip_prefix("name = \"")
                .and_then(|r| r.strip_suffix('"'))
            {
                name = n.to_string();
            } else if let Some(f) = l
                .strip_prefix("path = \"../lowerv4/tests/")
                .and_then(|r| r.strip_suffix('"'))
            {
                standalone.insert(f.to_string(), name.clone());
            }
        }
    }
    for (f, n) in &standalone {
        if n != stem(f) {
            bad.push(format!(
                "Cargo.toml: the [[test]] for {f} is named {n:?}; name it {:?} (ct keys it by name)",
                stem(f)
            ));
        }
    }

    // the modules of lowerv4_suite (file -> module name)
    let root = me.join("tests").join("lowerv4_suite.rs");
    let text = std::fs::read_to_string(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    let mut suite = BTreeMap::new();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    while let Some(l) = lines.next() {
        let Some(f) = l
            .strip_prefix("#[path = \"../../lowerv4/tests/")
            .and_then(|r| r.strip_suffix("\"]"))
        else {
            continue;
        };
        let m = lines
            .next()
            .and_then(|m| m.strip_prefix("mod "))
            .and_then(|m| m.strip_suffix(';'))
            .unwrap_or("");
        if m != format!("t_{}", stem(f)) {
            bad.push(format!(
                "lowerv4_suite.rs: {f} is `mod {m}`; write `mod t_{};` right after its #[path] line",
                stem(f)
            ));
        }
        if suite.insert(f.to_string(), m.to_string()).is_some() {
            bad.push(format!("lowerv4_suite.rs: {f} is listed twice"));
        }
    }

    let process = process_module_stems(&text);
    let mut iso = BTreeSet::new();
    for f in suite.keys() {
        if process.contains(stem(f)) {
            iso.insert(f.clone());
        }
    }
    for s in &process {
        if !suite.keys().any(|f| stem(f) == s) {
            bad.push(format!(
                "lowerv4_suite.rs: PROCESS_MODULES lists {s:?}, but there is no `mod t_{s};`"
            ));
        }
    }

    let listed: BTreeSet<String> = suite.keys().chain(standalone.keys()).cloned().collect();
    let missing: Vec<_> = files.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&files).collect();
    if !missing.is_empty() {
        bad.push(format!(
            "not registered: {missing:?}. Add `#[path = \"../../lowerv4/tests/<file>\"]` and `mod t_<stem>;` to \
             crates/gravity/lowerv4_it/tests/lowerv4_suite.rs, or, if the file needs its own crate root, \
             `[[test]] name = \"<stem>\" path = \"../lowerv4/tests/<file>\"` to crates/gravity/lowerv4_it/Cargo.toml"
        ));
    }
    if !gone.is_empty() {
        bad.push(format!(
            "registered but missing under {}: {gone:?}",
            dir.display()
        ));
    }
    for f in suite.keys().filter(|f| standalone.contains_key(*f)) {
        bad.push(format!(
            "{f} is both a module of lowerv4_suite and its own [[test]]: keep one"
        ));
    }

    for f in files.iter().filter(|f| listed.contains(*f)) {
        let src = std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        let in_iso = iso.contains(f);
        let in_shared = suite.contains_key(f) && !in_iso;
        if in_shared {
            if let Some(why) = standalone_reason(&src) {
                bad.push(format!(
                    "{f} {why}: it cannot share lowerv4_suite's unfiltered process; put it in PROCESS_MODULES or give it a [[test]] entry"
                ));
            }
        } else if in_iso {
            if let Some(p) = ROOT_ONLY.iter().find(|p| src.contains(**p)) {
                bad.push(format!(
                    "{f} has `{p}`: it needs its own crate root even in PROCESS_MODULES"
                ));
            }
            let tests = src.matches("#[test]").count();
            let guards = src.matches("crate::test_filter_present()").count();
            if tests != guards {
                bad.push(format!(
                    "{f} has {tests} #[test] functions but {guards} crate::test_filter_present() guards: every process-isolated test must return early in an unfiltered parent run"
                ));
            }
        } else if standalone.contains_key(f) {
            if ROOT_ONLY.iter().all(|p| !src.contains(*p)) {
                match standalone_reason(&src) {
                    Some(why) => bad.push(format!(
                        "{f} {why}: put it in PROCESS_MODULES; only current_exe or a global allocator needs its own crate root"
                    )),
                    None => bad.push(format!(
                        "{f} is its own [[test]] but can share a process: make it a shared module of lowerv4_suite"
                    )),
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "crates/gravity/lowerv4_it and crates/gravity/lowerv4/tests disagree:\n  {}",
        bad.join("\n  ")
    );
    assert!(
        files.len() > 50,
        "only {} lowerv4 test files under {}: wrong directory?",
        files.len(),
        dir.display()
    );
    assert!(
        suite.len() > 50,
        "only {} modules in {}: wrong file?",
        suite.len(),
        root.display()
    );
}
