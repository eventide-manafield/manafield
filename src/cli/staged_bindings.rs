use super::CliError;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Check the binding material produced by both v0 Compose renderers. Neither a
/// stale plan nor leftover environment variables may reactivate a removed slot.
pub(super) fn validate(directory: &Path, expected: Option<&Value>) -> Result<(), CliError> {
    let fail = CliError::Execution;
    let data = fs::read(directory.join("build-plan.json"))
        .map_err(|e| fail(format!("cannot read staged Build Plan: {e}")))?;
    let mut plan: Value = serde_json::from_slice(&data)
        .map_err(|e| fail(format!("invalid staged Build Plan JSON: {e}")))?;
    let saved = plan
        .as_object_mut()
        .and_then(|p| p.remove("bindingResolution"));
    if expected.is_some_and(|p| p != &plan) {
        return Err(fail("prepared Build Plan differs from the immutable Release; regenerate artifacts before deployment".into()));
    }
    let resolved =
        crate::build_plan::resolve_staged(&plan, &directory.join("modules")).map_err(fail)?;
    if saved.as_ref() != Some(&serde_json::json!(resolved)) {
        return Err(fail(
            "missing or stale binding resolution; regenerate staged artifacts".into(),
        ));
    }
    let allocations = check_services(directory, &plan, resolved.modules)?;
    check_allocations(directory, &plan, allocations)
}

type Allocations = BTreeSet<(String, String)>;

fn check_services(
    directory: &Path,
    plan: &Value,
    mut remaining: BTreeMap<String, BTreeMap<String, String>>,
) -> Result<Allocations, CliError> {
    let fail = CliError::Execution;
    let bytes = fs::read(directory.join("modules.compose.yml"))
        .map_err(|e| fail(format!("cannot read staged Module Compose: {e}")))?;
    let compose: Value = serde_yaml_ng::from_slice(&bytes)
        .map_err(|_| fail("invalid staged Module Compose".into()))?;
    let services = compose["services"]
        .as_object()
        .ok_or_else(|| fail("missing staged Module services".into()))?;
    let mut allocations = Allocations::new();
    for service in services.values() {
        let env = service["environment"]
            .as_object()
            .ok_or_else(|| fail("missing module environment".into()))?;
        let id = env
            .get("MANAFIELD_MODULE_ID")
            .and_then(Value::as_str)
            .ok_or_else(|| fail("missing staged Module ID".into()))?;
        let applied = remaining
            .remove(id)
            .ok_or_else(|| fail(format!("unexpected staged Module '{id}'")))?;
        let mut keys = BTreeSet::new();
        let mut mounts = BTreeSet::new();
        for (slot, target) in applied {
            let prefix = format!("MANAFIELD_BINDING_{}_", slot.to_ascii_uppercase());
            let key = format!("{prefix}TARGET");
            if env.get(&key).and_then(Value::as_str) != Some(&target) {
                return Err(fail(format!(
                    "staged binding target differs for '{id}.{slot}'"
                )));
            }
            keys.insert(key);
            if plan["resources"]
                .as_array()
                .is_some_and(|rs| rs.iter().any(|r| r["id"] == target))
            {
                for suffix in [
                    "ENDPOINT_HOST",
                    "ENDPOINT_PORT",
                    "CONFIG_DATABASE",
                    "CONFIG_SCHEMA",
                    "CONFIG_USERNAME",
                    "SECRET_PASSWORD_FILE",
                ] {
                    let key = format!("{prefix}{suffix}");
                    if !env
                        .get(&key)
                        .and_then(Value::as_str)
                        .is_some_and(|v| !v.is_empty())
                    {
                        return Err(fail(format!("missing staged resource setting '{key}'")));
                    }
                    keys.insert(key);
                }
                let password = format!("/run/manafield/bindings/{slot}/password");
                if env[&format!("{prefix}SECRET_PASSWORD_FILE")] != password {
                    return Err(fail(format!("incorrect secret path for '{id}.{slot}'")));
                }
                mounts.insert(password);
                let schema = env[&format!("{prefix}CONFIG_SCHEMA")].as_str().unwrap();
                allocations.insert((target, schema.to_owned()));
            }
        }
        if env
            .keys()
            .any(|key| key.starts_with("MANAFIELD_BINDING_") && !keys.contains(key))
        {
            return Err(fail(format!(
                "unexpected staged binding environment for '{id}'"
            )));
        }
        for volume in service["volumes"].as_array().into_iter().flatten() {
            let target = volume["target"]
                .as_str()
                .ok_or_else(|| fail(format!("invalid staged mount for '{id}'")))?;
            if target.starts_with("/run/manafield/bindings/") && !mounts.remove(target) {
                return Err(fail(format!("unexpected staged binding mount for '{id}'")));
            }
        }
        if !mounts.is_empty() {
            return Err(fail(format!("missing staged binding mount for '{id}'")));
        }
    }
    if !remaining.is_empty() {
        return Err(fail("missing staged Module services".into()));
    }
    Ok(allocations)
}

fn check_allocations(
    directory: &Path,
    plan: &Value,
    mut allocations: Allocations,
) -> Result<(), CliError> {
    let fail = CliError::Execution;
    let file = directory.join("postgresql-allocations.tsv");
    if file.exists() {
        let rows =
            fs::read_to_string(file).map_err(|e| fail(format!("cannot read allocations: {e}")))?;
        for row in rows.lines().filter(|row| !row.is_empty()) {
            let cols: Vec<_> = row.split('\t').collect();
            if cols.len() != 5 {
                return Err(fail("invalid staged allocation".into()));
            }
            if cols[2] == "mf_manafield_core_logging"
                && plan["core"]["bindings"]["loggingState"] == cols[0]
            {
                continue;
            }
            if !allocations.remove(&(cols[0].to_owned(), cols[2].to_owned())) {
                return Err(fail("unexpected staged PostgreSQL allocation".into()));
            }
        }
    }
    if !allocations.is_empty() {
        return Err(fail("missing staged PostgreSQL allocations".into()));
    }
    Ok(())
}
