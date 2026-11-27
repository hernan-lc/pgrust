//! Shared implementation for the workspace's integration-test registration
//! guards and ct-compatible process-isolated suite runners.
//!
//! The crate is deliberately dependency-free. Test packages use it only as a
//! dev-dependency and supply their crate-specific lists through
//! [`RegistryConfig`]; all repository layout and policy checks live here once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Repository-layout knobs for the normal case and for test-only packages
/// whose sources live in another package's `tests/` directory.
#[derive(Clone, Copy)]
pub struct RegistryPaths {
    /// Directory containing the integration test sources, relative to the
    /// test package's manifest directory.
    pub tests_dir: &'static str,
    /// Prefix used in the suite root's `#[path = "..."]` attributes.
    pub suite_path_prefix: &'static str,
    /// Prefix used by standalone `[[test]]` paths in Cargo.toml.
    pub manifest_path_prefix: &'static str,
}

pub const PACKAGE_TESTS: RegistryPaths = RegistryPaths {
    tests_dir: "tests",
    suite_path_prefix: "",
    manifest_path_prefix: "tests/",
};

/// Where the registration guard itself is compiled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardLocation {
    /// The guard is `mod t_registered` in the suite binary.
    SuiteModule,
    /// The guard is its own `[[test]]` target. This is useful for test-only
    /// packages whose integration test sources live outside the package.
    StandaloneTarget,
}

/// When a test file may remain its own `[[test]]` target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StandalonePolicy {
    /// Any reason recognized by the registration policy may justify a
    /// standalone target.
    AnyDocumentedReason,
    /// Only requirements of the crate root itself (for example a global
    /// allocator or current_exe) may justify a standalone target. Process-wide
    /// state must use PROCESS_MODULES instead.
    RootOnly,
}

/// Crate-specific policy for one registered integration-test suite.
#[derive(Clone, Copy)]
pub struct RegistryConfig {
    pub suite: &'static str,
    pub guard: &'static str,
    pub static_srcs: &'static [&'static str],
    pub rig_state: &'static [&'static str],
    pub root_only: &'static [&'static str],
    pub says: &'static [&'static str],
    pub serial: &'static [&'static str],
    pub process_state: &'static [&'static str],
    pub mutable: &'static [&'static str],
    pub paths: RegistryPaths,
    pub min_files: usize,
    pub min_shared_modules: usize,
    pub guard_location: GuardLocation,
    pub standalone_policy: StandalonePolicy,
}

pub const STANDARD_ROOT_ONLY: &[&str] = &["#[global_allocator]", "current_exe("];
pub const STANDARD_SAYS: &[&str] = &["process-wide", "process-global"];
pub const STANDARD_SERIAL: &[&str] = &["cancel", "timeout", "v2udf", "av2"];
pub const STANDARD_MUTABLE: &[&str] = &["Atomic", "Cell", "Mutex", "RwLock", "Once", "Lazy"];

/// True when this test process was explicitly selected by a test filter, or
/// when the suite coordinator marked it as the process-isolated child.
pub fn test_filter_present(child_env: &str) -> bool {
    if std::env::var_os(child_env).is_some() {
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

/// Run every process-isolated module once in a fresh copy of this test
/// executable and return the failing modules' diagnostics.
pub fn process_module_failures(child_env: &str, modules: &[&str]) -> Vec<String> {
    process_module_failures_with_args(Some(child_env), modules, &[])
}

fn process_module_failures_with_args(
    child_env: Option<&str>,
    modules: &[&str],
    extra_args: &[&str],
) -> Vec<String> {
    let exe = std::env::current_exe().expect("current test executable");
    let mut failed = Vec::new();
    for stem in modules {
        let filter = format!("t_{stem}::");
        let mut cmd = std::process::Command::new(&exe);
        cmd.arg(&filter).arg("--test-threads=1").args(extra_args);
        if let Some(child_env) = child_env {
            cmd.env(child_env, "1");
        }
        if let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR") {
            cmd.env("CARGO_MANIFEST_DIR", manifest);
        }
        let out = cmd.output().unwrap_or_else(|e| panic!("spawn {stem}: {e}"));
        if !out.status.success() {
            failed.push(format!(
                "{stem} rc={:?}\nstdout:\n{}\nstderr:\n{}",
                out.status.code(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    failed
}

/// Assert that every process-isolated module passes in its own child process.
pub fn assert_process_modules(child_env: &str, modules: &[&str]) {
    let failed = process_module_failures(child_env, modules);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Assert ignored legacy process-isolated modules without changing their
/// `#[ignore]` semantics. New suites should use the filter-aware model instead.
pub fn assert_ignored_process_modules(modules: &[&str]) {
    let failed = process_module_failures_with_args(None, modules, &["--ignored"]);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Count real one-line test attributes. Counting exact lines avoids treating
/// prose mentions of `#[test]` as tests; multiline attributes are intentionally
/// not counted as one-line tests here because the registered suites use the
/// canonical one-line form.
pub fn test_attribute_count(src: &str) -> usize {
    src.lines().filter(|l| l.trim() == "#[test]").count()
}

pub fn stem(file: &str) -> &str {
    file.strip_suffix("/main.rs")
        .or_else(|| file.strip_suffix(".rs"))
        .unwrap_or(file)
}

/// The `pub static` names in `src` (all capitals) that hold state: outside
/// thread_local! blocks, and neither plain data tables nor unit struct values.
fn pub_statics(src: &str, mutable: &[&str], out: &mut BTreeSet<String>) {
    let mut depth: i64 = 0;
    for l in src.lines() {
        if depth > 0 || l.contains("thread_local!") {
            depth += l.matches('{').count() as i64 - l.matches('}').count() as i64;
            continue;
        }
        let Some(rest) = l.trim_start().strip_prefix("pub static ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let caps = name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let ty = rest[name.len()..]
            .trim_start()
            .trim_start_matches(':')
            .trim_start();
        let ty = ty.split('=').next().unwrap_or("");
        let table =
            (ty.starts_with('&') || ty.starts_with('[')) && !mutable.iter().any(|m| ty.contains(m));
        let init = rest
            .split_once('=')
            .map_or("", |(_, i)| i.trim().trim_end_matches(';').trim());
        let table = table || (!init.is_empty() && init == ty.trim());
        if caps && !table && name.starts_with(|c: char| c.is_ascii_uppercase()) {
            out.insert(name);
        }
    }
}

fn rs_files(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_file() {
        out.push(p.to_path_buf());
        return;
    }
    for e in std::fs::read_dir(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())) {
        let p = e.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn standalone_reason(
    file: &str,
    src: &str,
    statics: &BTreeSet<String>,
    config: &RegistryConfig,
) -> Option<String> {
    let name = stem(file);
    // An empty serial list opts out of every serial-name heuristic. When a
    // suite opts in, ct's standard `runtime-` serial prefix is included too.
    let serial = if config.serial.is_empty() {
        None
    } else {
        config
            .serial
            .iter()
            .copied()
            .find(|p| name.contains(*p))
            .or(name.starts_with("runtime-").then_some("runtime-"))
    };
    if let Some(p) = serial {
        return Some(format!(
            "is named like ct's serial tail (`{p}`: it runs alone, its bounds are wall-clock time)"
        ));
    }
    if let Some(p) = config.root_only.iter().find(|p| src.contains(**p)) {
        return Some(format!("has `{p}`"));
    }
    if let Some(p) = config.says.iter().find(|p| src.contains(**p)) {
        return Some(format!("says its tests share `{p}` state"));
    }
    for l in src.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
        if l.contains("_seams::") && l.contains("::set(") {
            return Some(format!("sets a process-wide seam: `{l}`"));
        }
        if let Some(p) = config.process_state.iter().find(|p| l.contains(**p)) {
            return Some(format!("has `{p}` (process-wide state)"));
        }
        if let Some(p) = config.rig_state.iter().find(|p| l.contains(**p)) {
            return Some(format!("calls `{p}` (process-wide state)"));
        }
        if let Some(w) = l
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .find(|w| statics.contains(*w))
        {
            return Some(format!("uses the process-wide static `{w}`"));
        }
    }
    None
}

fn suite_modules(
    root: &Path,
    root_file: &str,
    path_prefix: &str,
) -> (BTreeMap<String, String>, Vec<String>) {
    let text = std::fs::read_to_string(root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    let mut suite = BTreeMap::new();
    let mut bad = Vec::new();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let attr_prefix = format!("#[path = \"{path_prefix}");
    while let Some(l) = lines.next() {
        let Some(f) = l
            .strip_prefix(&attr_prefix)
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
                "{root_file}: {f} is `mod {m}`; write `mod t_{};` right after its #[path] line",
                stem(f)
            ));
        }
        if suite.insert(f.to_string(), m.to_string()).is_some() {
            bad.push(format!("{root_file}: {f} is listed twice"));
        }
    }
    (suite, bad)
}

/// Stems listed in a suite root's PROCESS_MODULES array. The parser extracts
/// quoted strings between the first `[` and the closing `]`, so rustfmt may
/// keep the array inline or multiline.
pub fn process_module_stems(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some((_, rest)) = text.split_once("const PROCESS_MODULES") else {
        return out;
    };
    let Some(eq) = rest.find('=') else {
        return out;
    };
    let Some(start) = rest[eq..].find('[').map(|i| eq + i) else {
        return out;
    };
    let Some(end) = rest[start..].find(']') else {
        return out;
    };
    let body = &rest[start + 1..start + end];
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut s = String::new();
        for c in chars.by_ref() {
            if c == '"' {
                break;
            }
            s.push(c);
        }
        if !s.is_empty() {
            out.insert(s);
        }
    }
    out
}

fn strip_inline_comment(line: &str) -> &str {
    // Manifest lines relevant here contain no '#' in their values. Treat a
    // comment-starting line as empty and keep simple inline comments from
    // creating phantom [[test]] entries.
    let line = line.trim();
    if line.starts_with('#') {
        ""
    } else {
        line.split_once('#')
            .map_or(line, |(head, _)| head.trim_end())
    }
}

fn manifest_tests(
    me: &Path,
    config: &RegistryConfig,
) -> (
    BTreeMap<String, String>,
    BTreeSet<String>,
    bool,
    bool,
    Vec<String>,
) {
    let toml = std::fs::read_to_string(me.join("Cargo.toml")).unwrap();
    let root_file = format!("{}.rs", config.suite);
    let mut entries: Vec<(String, Option<String>, bool)> = Vec::new();
    let mut section = "";
    for raw in toml.lines() {
        let l = strip_inline_comment(raw);
        if l.is_empty() {
            continue;
        }
        if l.starts_with('[') {
            section = l;
            if l == "[[test]]" {
                entries.push((String::new(), None, false));
            }
        } else if let Some(e) = entries.last_mut().filter(|_| section == "[[test]]") {
            if let Some(n) = l
                .strip_prefix("name = \"")
                .and_then(|r| r.strip_suffix('"'))
            {
                e.0 = n.to_string();
            } else if let Some(f) = l
                .strip_prefix("path = \"")
                .and_then(|r| r.strip_suffix('"'))
            {
                e.1 = Some(f.to_string());
            } else if l.starts_with("required-features") {
                e.2 = true;
            }
        }
    }

    let mut bad = Vec::new();
    let mut targets = BTreeMap::new();
    let mut gated = BTreeSet::new();
    let mut suite_target = false;
    let mut guard_target = false;
    for (n, path, g) in entries {
        let Some(path) = path else {
            bad.push(format!(
                "Cargo.toml: the [[test]] {n:?} has no `path = \"<test source>\"` line"
            ));
            continue;
        };
        if path == format!("tests/{root_file}") {
            if n == config.suite {
                suite_target = true;
            }
            continue;
        }
        if path == format!("tests/{}", config.guard) {
            match config.guard_location {
                GuardLocation::StandaloneTarget => {
                    if n == stem(config.guard) {
                        guard_target = true;
                    } else {
                        bad.push(format!(
                            "Cargo.toml: the guard [[test]] for tests/{} is named {n:?}; name it {:?}",
                            config.guard,
                            stem(config.guard)
                        ));
                    }
                }
                GuardLocation::SuiteModule => bad.push(format!(
                    "Cargo.toml: the guard tests/{} is its own [[test]]; keep it as the suite module t_registered",
                    config.guard
                )),
            }
            continue;
        }
        let Some(f) = path.strip_prefix(config.paths.manifest_path_prefix) else {
            bad.push(format!(
                "Cargo.toml: the [[test]] {n:?} path {path:?} does not start with {:?}",
                config.paths.manifest_path_prefix
            ));
            continue;
        };
        if g {
            gated.insert(f.to_string());
        }
        targets.insert(f.to_string(), n);
    }
    (targets, gated, suite_target, guard_target, bad)
}

fn registration_errors_at(me: &Path, config: &RegistryConfig) -> Vec<String> {
    let dir = me.join(config.paths.tests_dir);
    let root_file = format!("{}.rs", config.suite);
    let mut files = BTreeSet::new();
    for e in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_file() && name.ends_with(".rs") && name != root_file {
            files.insert(name);
        } else if p.is_dir() && p.join("main.rs").is_file() {
            files.insert(format!("{name}/main.rs"));
        }
    }
    let mut bad = Vec::new();

    let (targets, gated, suite_target, guard_target, manifest_bad) = manifest_tests(me, config);
    bad.extend(manifest_bad);
    if config.guard_location == GuardLocation::StandaloneTarget && !guard_target {
        bad.push(format!(
            "Cargo.toml: no [[test]] name = {:?} with path = \"tests/{}\"",
            stem(config.guard),
            config.guard
        ));
    }
    if !suite_target {
        bad.push(format!(
            "Cargo.toml: no [[test]] name = \"{}\" with path = \"tests/{root_file}\"",
            config.suite
        ));
    }
    for (f, n) in &targets {
        if n != stem(f) {
            bad.push(format!(
                "Cargo.toml: the [[test]] for {f} is named {n:?}; name it {:?} (ct keys by name)",
                stem(f)
            ));
        }
    }

    let root = me.join("tests").join(&root_file);
    let (suite_all, suite_bad) = suite_modules(&root, &root_file, config.paths.suite_path_prefix);
    bad.extend(suite_bad);
    if config.guard_location == GuardLocation::SuiteModule && !suite_all.contains_key(config.guard)
    {
        bad.push(format!(
            "{root_file}: this guard ({}) is not its module t_registered",
            config.guard
        ));
    }
    let root_text =
        std::fs::read_to_string(&root).unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    let process_stems = process_module_stems(&root_text);
    let mut suite = BTreeMap::new();
    let mut iso = BTreeMap::new();
    for (f, m) in suite_all {
        if process_stems.contains(stem(&f)) {
            iso.insert(f, m);
        } else {
            suite.insert(f, m);
        }
    }
    for isostem in &process_stems {
        if !iso.keys().any(|f| stem(f) == isostem) {
            bad.push(format!(
                "{root_file}: PROCESS_MODULES lists {isostem:?}, but there is no `mod t_{isostem};`"
            ));
        }
    }

    let listed: BTreeSet<String> = suite
        .keys()
        .chain(iso.keys())
        .chain(targets.keys())
        .cloned()
        .collect();
    let missing: Vec<_> = files.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&files).collect();
    if !missing.is_empty() {
        bad.push(format!(
            "not registered: {missing:?}. Add `#[path = \"{}<file>\"]` and `mod t_<stem>;` to {}, or, if the file cannot be a module, `[[test]] name = \"<stem>\" path = \"{}<file>\"` to {}",
            config.paths.suite_path_prefix,
            root.display(),
            config.paths.manifest_path_prefix,
            me.join("Cargo.toml").display()
        ));
    }
    if !gone.is_empty() {
        bad.push(format!(
            "registered but missing under {}: {gone:?}",
            dir.display()
        ));
    }
    for f in suite.keys().filter(|f| targets.contains_key(*f)) {
        bad.push(format!(
            "{f} is both a module of {} and its own [[test]]: keep one",
            config.suite
        ));
    }
    for f in iso.keys().filter(|f| targets.contains_key(*f)) {
        bad.push(format!(
            "{f} is both a module of a process-isolated suite and its own [[test]]: keep one"
        ));
    }

    let mut srcs = Vec::new();
    config
        .static_srcs
        .iter()
        .for_each(|s| rs_files(&me.join(s), &mut srcs));
    let mut statics = BTreeSet::new();
    for p in &srcs {
        pub_statics(
            &std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())),
            config.mutable,
            &mut statics,
        );
    }
    for f in files
        .iter()
        .filter(|f| *f != config.guard && listed.contains(*f))
    {
        let src = std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        let in_shared = suite.contains_key(f);
        let in_iso = iso.contains_key(f);
        match (in_shared, in_iso, standalone_reason(f, &src, &statics, config)) {
            (true, false, Some(why)) => bad.push(format!(
                "{f} {why}: it cannot share {}'s process; put it in a process-isolated suite or give it a [[test]] entry",
                config.suite
            )),
            (false, true, _) => {
                if let Some(pat) = config.root_only.iter().find(|p| src.contains(**p)) {
                    bad.push(format!(
                        "{f} has `{pat}`: it needs its own crate root even in a process-isolated suite"
                    ));
                }
                let tests = test_attribute_count(&src);
                let guards = src.matches("crate::test_filter_present()").count();
                if tests != guards {
                    bad.push(format!(
                        "{f} has {tests} #[test] functions but {guards} crate::test_filter_present() guards: every process-isolated test must return early in an unfiltered parent run"
                    ));
                }
            }
            (false, false, reason) => {
                if gated.contains(f) {
                    continue;
                }
                let root_only = config.root_only.iter().find(|p| src.contains(**p));
                match config.standalone_policy {
                    StandalonePolicy::AnyDocumentedReason => {
                        if reason.is_none() {
                            bad.push(format!(
                                "{f} is its own [[test]] but has none of a name of {:?}, {:?}, {:?}, {:?}, {:?}, a seam set, a process-wide static or required-features: make it a module of {}",
                                config.serial,
                                config.root_only,
                                config.says,
                                config.process_state,
                                config.rig_state,
                                config.suite
                            ));
                        }
                    }
                    StandalonePolicy::RootOnly => {
                        if root_only.is_none() {
                            if let Some(why) = reason {
                                bad.push(format!(
                                    "{f} {why}: put it in PROCESS_MODULES; only {:?} may keep its own crate root",
                                    config.root_only
                                ));
                            } else {
                                bad.push(format!(
                                    "{f} is its own [[test]] but can share a process: make it a shared module of {}",
                                    config.suite
                                ));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let gone_src: Vec<_> = config
        .static_srcs
        .iter()
        .filter(|s| !me.join(s).exists())
        .collect();
    if !gone_src.is_empty() {
        bad.push(format!(
            "STATIC_SRCS not found under {}: {gone_src:?}",
            me.display()
        ));
    }
    if files.len() < config.min_files {
        bad.push(format!(
            "only {} test files under {}: wrong directory?",
            files.len(),
            dir.display()
        ));
    }
    if suite.len() < config.min_shared_modules {
        bad.push(format!(
            "only {} shared modules in {}: wrong file?",
            suite.len(),
            root.display()
        ));
    }
    bad
}

/// Validate the package identified by its runtime CARGO_MANIFEST_DIR.
pub fn registration_errors(config: &RegistryConfig) -> Vec<String> {
    let me = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR unset: run under cargo test (D793-b)");
    registration_errors_at(Path::new(&me), config)
}

/// Assert that tests/, the suite root and Cargo.toml agree for this package.
pub fn assert_registered(config: &RegistryConfig) {
    let bad = registration_errors(config);
    assert!(
        bad.is_empty(),
        "tests/ and its test targets disagree:\n  {}",
        bad.join("\n  ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_modules_parse_inline_and_multiline() {
        let inline = r#"const PROCESS_MODULES: &[&str] = &["one", "two"];"#;
        let multiline = "const PROCESS_MODULES: &[&str] = &[\n    \"one\",\n    \"two\",\n];";
        for text in [inline, multiline] {
            let got = process_module_stems(text);
            assert!(got.contains("one"));
            assert!(got.contains("two"));
            assert_eq!(got.len(), 2);
        }
    }

    #[test]
    fn test_attributes_ignore_comments() {
        let src = "// mentions #[test] in prose\n#[test]\nfn yes() {}\n";
        assert_eq!(test_attribute_count(src), 1);
    }

    #[test]
    fn process_filter_accepts_positional_filter() {
        // This unit test itself always runs with a filter argument when the
        // harness is filtered and without one in a full run, so exercise the
        // parser's env-var fast path rather than depending on argv.
        unsafe { std::env::set_var("TEST_REGISTRY_TEST_CHILD", "1") };
        assert!(test_filter_present("TEST_REGISTRY_TEST_CHILD"));
        unsafe { std::env::remove_var("TEST_REGISTRY_TEST_CHILD") };
    }

    const NO_STRINGS: &[&str] = &[];
    const ROOT_ONLY: &[&str] = &["#[global_allocator]", "current_exe("];
    const PROCESS_STATE: &[&str] = &["pgtz::init_seams"];
    const LOWERV4_LIKE_PATHS: RegistryPaths = RegistryPaths {
        tests_dir: "../lowerv4/tests",
        suite_path_prefix: "../../lowerv4/tests/",
        manifest_path_prefix: "../lowerv4/tests/",
    };
    const LOWERV4_LIKE_CONFIG: RegistryConfig = RegistryConfig {
        suite: "lowerv4_suite",
        guard: "registered.rs",
        static_srcs: NO_STRINGS,
        rig_state: NO_STRINGS,
        root_only: ROOT_ONLY,
        says: NO_STRINGS,
        serial: NO_STRINGS,
        process_state: PROCESS_STATE,
        mutable: NO_STRINGS,
        paths: LOWERV4_LIKE_PATHS,
        min_files: 0,
        min_shared_modules: 0,
        guard_location: GuardLocation::StandaloneTarget,
        standalone_policy: StandalonePolicy::RootOnly,
    };

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn lowerv4_like_fixture(name: &str) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("test_registry_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let pkg = base.join("lowerv4_it");
        let tests = base.join("lowerv4/tests");
        write(
            &pkg.join("Cargo.toml"),
            r#"# a comment mentioning [[test]] must not create a target
[package]
name = "fixture"

[lib]
path = "../lowerv4/tests/common/mod.rs"

[[test]]
name = "registered"
path = "tests/registered.rs"

[[test]]
name = "lowerv4_suite"
path = "tests/lowerv4_suite.rs"

[[test]]
name = "alone"
path = "../lowerv4/tests/alone.rs"
"#,
        );
        write(&pkg.join("tests/registered.rs"), "");
        write(
            &pkg.join("tests/lowerv4_suite.rs"),
            r#"#[path = "../../lowerv4/tests/shared.rs"]
mod t_shared;
#[path = "../../lowerv4/tests/iso.rs"]
mod t_iso;

const PROCESS_MODULES: &[&str] = &["iso"];
"#,
        );
        write(&tests.join("common/mod.rs"), "");
        write(&tests.join("shared.rs"), "#[test]\nfn shared_ok() {}\n");
        write(
            &tests.join("iso.rs"),
            "fn setup() { pgtz::init_seams(); }\n#[test]\nfn iso_ok() {\n    if !crate::test_filter_present() {\n        return;\n    }\n}\n",
        );
        write(
            &tests.join("alone.rs"),
            "#[test]\nfn alone_ok() {\n    let _ = std::env::current_exe();\n}\n",
        );
        pkg
    }

    #[test]
    fn lowerv4_like_layout_passes() {
        let pkg = lowerv4_like_fixture("passes");
        let errors = registration_errors_at(&pkg, &LOWERV4_LIKE_CONFIG);
        assert!(errors.is_empty(), "{errors:#?}");
    }

    #[test]
    fn lowerv4_like_layout_requires_iso_for_process_state() {
        let pkg = lowerv4_like_fixture("shared_iso");
        let root = pkg.join("tests/lowerv4_suite.rs");
        let text = std::fs::read_to_string(&root).unwrap();
        std::fs::write(
            &root,
            text.replace(
                "const PROCESS_MODULES: &[&str] = &[\"iso\"];",
                "const PROCESS_MODULES: &[&str] = &[];",
            ),
        )
        .unwrap();
        let errors = registration_errors_at(&pkg, &LOWERV4_LIKE_CONFIG);
        assert!(
            errors.iter().any(|e| e.contains("cannot share")),
            "{errors:#?}"
        );
    }

    #[test]
    fn root_only_policy_rejects_unneeded_standalone() {
        let pkg = lowerv4_like_fixture("standalone");
        std::fs::write(
            pkg.join("../lowerv4/tests/alone.rs"),
            "#[test]\nfn alone_ok() {}\n",
        )
        .unwrap();
        let errors = registration_errors_at(&pkg, &LOWERV4_LIKE_CONFIG);
        assert!(
            errors.iter().any(|e| e.contains("can share a process")),
            "{errors:#?}"
        );
    }

    #[test]
    fn empty_serial_list_disables_runtime_prefix_heuristic() {
        let statics = BTreeSet::new();
        assert!(standalone_reason("runtime-x.rs", "", &statics, &LOWERV4_LIKE_CONFIG).is_none());

        let mut standard = LOWERV4_LIKE_CONFIG;
        standard.serial = STANDARD_SERIAL;
        let why = standalone_reason("runtime-x.rs", "", &statics, &standard).unwrap();
        assert!(why.contains("runtime-"), "{why}");
    }
}
