use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

const SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

// Local exceptions need a reason here. Keep this list empty unless the shape
// genuinely cannot be represented by workspace inheritance.
const EXCEPTIONS: [(&str, &str, &str); 1] = [(
    "crates/_support/types/types_storage/Cargo.toml",
    "libc",
    "no-default-features consumer; the shared libc baseline keeps default features for the rest of the workspace",
)];

#[derive(Clone)]
struct Row {
    manifest: String,
    section: String,
    name: String,
    version: String,
    workspace: bool,
    spec_repr: String,
}

struct Hygiene {
    duplicate_members: Vec<String>,
    unused_workspace_deps: Vec<String>,
}

impl Hygiene {
    fn errors(&self) -> usize {
        self.duplicate_members.len() + self.unused_workspace_deps.len()
    }
}

pub(crate) fn run(root: &Path, args: &[String]) -> Result<i32, String> {
    let mut inventory_flag = false;
    let mut enforce = false;
    for arg in args {
        match arg.as_str() {
            "--inventory" => inventory_flag = true,
            "--enforce" => enforce = true,
            other => return Err(format!("unknown workspace-deps option '{other}'")),
        }
    }

    let (inventory, violations) = scan(root);
    let hygiene = workspace_hygiene(root, &inventory)?;
    let hygiene_errors = hygiene.errors();

    if inventory_flag || !enforce {
        print_inventory(&inventory);
        println!("workspace hygiene findings: {hygiene_errors}");
    }
    if !violations.is_empty() && (inventory_flag || !enforce) {
        println!(
            "\nnon-workspace entries outside exceptions: {}",
            violations.len()
        );
        print_violations(&violations);
    }
    if hygiene_errors != 0 && (inventory_flag || !enforce) {
        print_hygiene(&hygiene);
    }
    if enforce && (!violations.is_empty() || hygiene_errors != 0) {
        print_violations(&violations);
        print_hygiene(&hygiene);
        eprintln!(
            "\nerror: {} external dependency entries do not use workspace inheritance; {} workspace hygiene findings",
            violations.len(),
            hygiene_errors
        );
        return Ok(1);
    }
    Ok(0)
}

fn scan(root: &Path) -> (BTreeMap<String, Vec<Row>>, Vec<Row>) {
    let mut inventory: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut violations = Vec::new();
    let mut manifests = Vec::new();
    if let Err(err) = collect_manifests(&root.join("crates"), &mut manifests) {
        eprintln!("crates: cannot scan Cargo manifests: {err}");
        return (inventory, violations);
    }
    manifests.sort();

    for manifest in manifests {
        let Ok(rel_path) = manifest.strip_prefix(root) else {
            continue;
        };
        let rel = crate::rel_posix(rel_path);
        let data = match read_toml(&manifest) {
            Ok(data) => data,
            Err(err) => {
                eprintln!("{rel}: cannot parse: {err}");
                continue;
            }
        };
        for (section, table) in dep_tables(&data) {
            let mut names = table.keys().collect::<Vec<_>>();
            names.sort();
            for name in names {
                let value = &table[name];
                let Some((has_path, has_version, workspace, version, spec_repr)) = spec_info(value)
                else {
                    continue;
                };
                if has_path || (!has_version && !workspace) {
                    continue;
                }
                let row = Row {
                    manifest: rel.clone(),
                    section: section.clone(),
                    name: name.clone(),
                    version,
                    workspace,
                    spec_repr,
                };
                inventory.entry(name.clone()).or_default().push(row.clone());
                let excepted = EXCEPTIONS
                    .iter()
                    .any(|(manifest, dep, _)| *manifest == rel && *dep == *name);
                if !row.workspace && !excepted {
                    violations.push(row);
                }
            }
        }
    }
    (inventory, violations)
}

fn workspace_hygiene(
    root: &Path,
    inventory: &BTreeMap<String, Vec<Row>>,
) -> Result<Hygiene, String> {
    let data = read_toml(&root.join("Cargo.toml")).map_err(|err| format!("Cargo.toml: {err}"))?;
    let empty = Table::new();
    let workspace = data
        .get("workspace")
        .and_then(Value::as_table)
        .unwrap_or(&empty);

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(Value::Array(members)) = workspace.get("members") {
        for member in members {
            let member = value_as_plain_string(member);
            let member = member.trim_end_matches('/').to_string();
            *counts.entry(member).or_insert(0) += 1;
        }
    }
    let duplicate_members = counts
        .into_iter()
        .filter_map(|(member, count)| (count > 1).then_some(member))
        .collect();

    let workspace_deps = workspace
        .get("dependencies")
        .and_then(Value::as_table)
        .map(|table| table.keys().cloned().collect::<BTreeSet<_>>())
        .unwrap_or_default();
    let used_deps = inventory.keys().cloned().collect::<BTreeSet<_>>();
    let unused_workspace_deps = workspace_deps.difference(&used_deps).cloned().collect();

    Ok(Hygiene {
        duplicate_members,
        unused_workspace_deps,
    })
}

fn dep_tables(data: &Table) -> Vec<(String, &Table)> {
    let mut out = Vec::new();
    for section in SECTIONS {
        if let Some(Value::Table(table)) = data.get(section) {
            out.push((section.to_string(), table));
        }
    }
    if let Some(Value::Table(targets)) = data.get("target") {
        let mut target_names = targets.keys().collect::<Vec<_>>();
        target_names.sort();
        for target in target_names {
            let Some(Value::Table(target_data)) = targets.get(target) else {
                continue;
            };
            for section in SECTIONS {
                if let Some(Value::Table(table)) = target_data.get(section) {
                    out.push((format!("target.{target}.{section}"), table));
                }
            }
        }
    }
    out
}

fn spec_info(value: &Value) -> Option<(bool, bool, bool, String, String)> {
    match value {
        Value::String(version) => Some((
            false,
            true,
            false,
            version.clone(),
            format!("{{'version': {}}}", py_string_repr(version)),
        )),
        Value::Table(table) => {
            let has_path = table.contains_key("path");
            let has_version = table.contains_key("version");
            let workspace = table.get("workspace").and_then(Value::as_bool) == Some(true);
            let version = table
                .get("version")
                .map(value_as_plain_string)
                .unwrap_or_else(|| "workspace".to_string());
            Some((
                has_path,
                has_version,
                workspace,
                version,
                py_value_repr(&Value::Table(table.clone())),
            ))
        }
        _ => None,
    }
}

fn print_inventory(inventory: &BTreeMap<String, Vec<Row>>) {
    println!("external dependency names: {}", inventory.len());
    println!(
        "external dependency entries: {}",
        inventory.values().map(Vec::len).sum::<usize>()
    );
    let mut rows = inventory.iter().collect::<Vec<_>>();
    rows.sort_by(|(left_name, left), (right_name, right)| {
        right
            .len()
            .cmp(&left.len())
            .then_with(|| left_name.cmp(right_name))
    });
    for (name, rows) in rows {
        let versions = rows
            .iter()
            .map(|row| row.version.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ");
        let inherited = rows.iter().filter(|row| row.workspace).count();
        println!(
            "{name}: entries={} inherited={inherited} versions={versions}",
            rows.len()
        );
    }
}

fn print_violations(violations: &[Row]) {
    for row in violations {
        println!(
            "{}: [{}] {} uses local spec {}",
            row.manifest, row.section, row.name, row.spec_repr
        );
    }
}

fn print_hygiene(hygiene: &Hygiene) {
    for member in &hygiene.duplicate_members {
        println!(
            "Cargo.toml: workspace member {} is listed more than once",
            py_string_repr(member)
        );
    }
    for name in &hygiene.unused_workspace_deps {
        println!("Cargo.toml: [workspace.dependencies] {name} is not used by any member manifest");
    }
}

fn read_toml(path: &Path) -> Result<Table, String> {
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    text.parse::<Table>().map_err(|err| err.to_string())
}

fn collect_manifests(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() {
            collect_manifests(&path, out)?;
        } else if file_type.is_file() && entry.file_name() == "Cargo.toml" {
            out.push(path);
        }
    }
    Ok(())
}

fn value_as_plain_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Boolean(value) => {
            if *value {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        other => py_value_repr(other),
    }
}

fn py_value_repr(value: &Value) -> String {
    match value {
        Value::String(value) => py_string_repr(value),
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Boolean(value) => {
            if *value {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Value::Datetime(value) => py_string_repr(&value.to_string()),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(py_value_repr)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Table(table) => format!(
            "{{{}}}",
            table
                .iter()
                .map(|(key, value)| format!("{}: {}", py_string_repr(key), py_value_repr(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn py_string_repr(value: &str) -> String {
    let mut out = String::from("'");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch => out.push(ch),
        }
    }
    out.push('\'');
    out
}
