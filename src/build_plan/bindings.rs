//! Resolve explicit selections only, against the descriptors in this release.
//! No live Registry lookups, provider discovery, or provisioning here.
use super::{BuildPlan, validation::validate_binding_slot};
use crate::core::{CapabilityDescriptor, ModuleDescriptor, validate_module};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BindingResolution {
    pub modules: BTreeMap<String, BTreeMap<String, String>>,
    pub warnings: Vec<BindingWarning>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BindingWarning {
    consumer: String,
    slot: String,
    target: String,
    code: String,
}

impl BindingResolution {
    pub fn report(&self) {
        for warning in &self.warnings {
            eprintln!(
                "warning: {} {}.{} -> {}",
                warning.code, warning.consumer, warning.slot, warning.target
            );
        }
    }
}

pub(super) fn resolve(plan: &BuildPlan, directory: &Path) -> Result<BindingResolution, String> {
    let mut descriptors = BTreeMap::new();
    for module in &plan.modules {
        let id = &module.id;
        if !super::validation::valid_instance_id(id) {
            return Err(format!("invalid manifest directory for module '{id}'"));
        }
        let path = directory.join(id).join("manafield.module.json");
        let bytes = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let descriptor: ModuleDescriptor = serde_json::from_slice(&bytes)
            .map_err(|e| format!("invalid manifest for '{id}': {e}"))?;
        if descriptor.id != *id {
            return Err(format!("expected module '{id}', found '{}'", descriptor.id));
        }
        validate_module(&descriptor).map_err(|e| format!("invalid manifest for '{id}': {e}"))?;
        descriptors.insert(id.clone(), descriptor);
    }
    resolve_slots(plan, &descriptors)
}

fn resolve_slots(
    plan: &BuildPlan,
    descriptors: &BTreeMap<String, ModuleDescriptor>,
) -> Result<BindingResolution, String> {
    let mut providers = BTreeMap::new();
    for (id, descriptor) in descriptors {
        providers.insert(id, descriptor.provides.capabilities.as_slice());
    }
    // Same contract as the v0 provider in deploy/compose.yml and register.sh.
    let postgres = [CapabilityDescriptor {
        id: "database.postgresql".into(),
        version: "1.0.0".into(),
    }];
    for resource in &plan.resources {
        let capabilities = match resource.provider.as_str() {
            "postgresql" => postgres.as_slice(),
            other => return Err(format!("unsupported Resource provider '{other}'")),
        };
        providers.insert(&resource.id, capabilities);
    }

    let mut modules = BTreeMap::new();
    let mut warnings = vec![];
    for module in &plan.modules {
        let id = &module.id;
        let requirements = &descriptors[id].requires.capabilities;
        for slot in module.bindings.keys() {
            if !requirements.contains_key(slot) {
                return Err(format!("undeclared binding slot '{id}.{slot}'"));
            }
        }
        let mut applied = BTreeMap::new();
        let mut env_keys = BTreeSet::new();
        for (slot, req) in requirements {
            validate_binding_slot(id, slot)?;
            if !env_keys.insert(slot.to_ascii_uppercase()) {
                return Err(format!(
                    "binding slots collide in the environment for '{id}.{slot}'"
                ));
            }
            let range = VersionReq::parse(&req.version)
                .map_err(|e| format!("invalid version requirement for '{id}.{slot}': {e}"))?;
            let Some(target) = module.bindings.get(slot) else {
                if req.optional {
                    continue;
                }
                return Err(format!(
                    "required binding '{id}.{slot}' is missing ({})",
                    req.id
                ));
            };
            let provider = providers.get(target);
            let capability = provider.and_then(|caps| caps.iter().find(|c| c.id == req.id));
            let warning = |code: &str| BindingWarning {
                consumer: id.clone(),
                slot: slot.clone(),
                target: target.clone(),
                code: code.into(),
            };
            let Some(capability) = capability else {
                let code = if provider.is_none() {
                    "TARGET_MISSING_OR_DISABLED"
                } else {
                    "CAPABILITY_ID_MISMATCH"
                };
                if !req.optional {
                    return Err(format!(
                        "{code}: required binding '{id}.{slot}' -> '{target}' ({})",
                        req.id
                    ));
                }
                warnings.push(warning(code));
                continue;
            };
            let version = Version::parse(&capability.version).map_err(|e| {
                format!("invalid provided version for '{target}' ({}): {e}", req.id)
            })?;
            if !range.matches(&version) {
                warnings.push(warning("CAPABILITY_VERSION_MISMATCH"));
            }
            applied.insert(slot.clone(), target.clone());
        }
        modules.insert(id.clone(), applied);
    }
    Ok(BindingResolution { modules, warnings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn plan(bindings: Value) -> BuildPlan {
        serde_json::from_value(json!({
            "version":0,"instanceId":"test","core":{"source":{"repository":"example","ref":"main"}},
            "runtimeProviders":[],"deployment":{"modulesNetwork":"modules","edgeNetwork":"edge"},
            "modules":[{"id":"wiki","source":{"type":"dir"},"build":{"type":"docker","context":".","dockerfile":"Dockerfile"},"bindings":bindings}],
            "resources":[{"id":"pg","provider":"postgresql"}]
        })).unwrap()
    }

    fn wiki() -> ModuleDescriptor {
        serde_json::from_value(json!({
            "id":"wiki","name":"Wiki","version":"1","operations":[],
            "requires":{"capabilities":{
                "state":{"id":"database.postgresql","version":"^1.0.0"},
                "account":{"id":"identity.session","version":"^1.0.0","optional":true}
            }},
            "provides":{"capabilities":[{"id":"wiki.revision","version":"1.0.0"}]}
        }))
        .unwrap()
    }

    fn account(id: &str) -> ModuleDescriptor {
        serde_json::from_value(json!({
            "id":id,"name":"Auth","version":"1","operations":[],
            "provides":{"capabilities":[{"id":"identity.session","version":"1.0.0"}]}
        }))
        .unwrap()
    }

    #[test]
    fn optional_unbound_never_selects_a_provider() {
        let plan = plan(json!({"state":"pg"}));
        let mut descriptors = BTreeMap::from([("wiki".into(), wiki())]);
        for candidate in ["auth1", "auth2", "auth3"] {
            let result = resolve_slots(&plan, &descriptors).unwrap();
            assert_eq!(result.modules["wiki"], plan.modules[0].bindings);
            assert!(result.warnings.is_empty());
            descriptors.insert(candidate.into(), account(candidate));
        }
    }

    #[test]
    fn explicit_missing_or_incompatible_target_only_skips_optional_slots() {
        for (target, code) in [
            ("gone", "TARGET_MISSING_OR_DISABLED"),
            ("pg", "CAPABILITY_ID_MISMATCH"),
        ] {
            let plan = plan(json!({"state":"pg","account":target}));
            let mut descriptors =
                BTreeMap::from([("wiki".into(), wiki()), ("auth".into(), account("auth"))]);
            let result = resolve_slots(&plan, &descriptors).unwrap();
            assert_eq!(
                result.modules["wiki"],
                BTreeMap::from([("state".into(), "pg".into())])
            );
            assert_eq!(result.warnings[0].code, code);
            assert_eq!(plan.modules[0].bindings["account"], target);
            descriptors
                .get_mut("wiki")
                .unwrap()
                .requires
                .capabilities
                .get_mut("account")
                .unwrap()
                .optional = false;
            assert!(
                resolve_slots(&plan, &descriptors)
                    .unwrap_err()
                    .contains(code)
            );
        }
    }

    #[test]
    fn required_unbound_unknown_slot_and_ambiguous_env_keys_fail() {
        let mut descriptors = BTreeMap::from([("wiki".into(), wiki())]);
        assert!(
            resolve_slots(&plan(json!({})), &descriptors)
                .unwrap_err()
                .contains("wiki.state")
        );
        assert!(
            resolve_slots(&plan(json!({"state":"pg","typo":"pg"})), &descriptors)
                .unwrap_err()
                .contains("undeclared")
        );
        let reqs = &mut descriptors.get_mut("wiki").unwrap().requires.capabilities;
        reqs.insert("ACCOUNT".into(), reqs["account"].clone());
        assert!(
            resolve_slots(&plan(json!({"state":"pg"})), &descriptors)
                .unwrap_err()
                .contains("collide")
        );
    }

    #[test]
    fn version_mismatch_warns_without_disabling_either_kind() {
        let plan = plan(json!({"state":"pg","account":"auth"}));
        let mut module = wiki();
        for req in module.requires.capabilities.values_mut() {
            req.version = "^2.0.0".into();
        }
        let descriptors =
            BTreeMap::from([("wiki".into(), module), ("auth".into(), account("auth"))]);
        let result = resolve_slots(&plan, &descriptors).unwrap();
        assert_eq!(result.modules["wiki"], plan.modules[0].bindings);
        assert_eq!(result.warnings.len(), 2);
        assert!(
            result
                .warnings
                .iter()
                .all(|w| w.code == "CAPABILITY_VERSION_MISMATCH")
        );
    }

    #[test]
    fn reciprocal_optional_bindings_need_no_start_order() {
        let mut plan = plan(json!({"state":"pg","account":"auth"}));
        let mut auth = account("auth");
        auth.requires = serde_json::from_value(
            json!({"capabilities":{"wiki":{"id":"wiki.revision","version":"^1","optional":true}}}),
        )
        .unwrap();
        let mut peer = serde_json::to_value(&plan.modules[0]).unwrap();
        peer["id"] = json!("auth");
        peer["bindings"] = json!({"wiki":"wiki"});
        plan.modules.push(serde_json::from_value(peer).unwrap());
        let descriptors = BTreeMap::from([("wiki".into(), wiki()), ("auth".into(), auth)]);
        let result = resolve_slots(&plan, &descriptors).unwrap();
        assert_eq!(result.modules["wiki"]["account"], "auth");
        assert_eq!(result.modules["auth"]["wiki"], "wiki");
        assert!(result.warnings.is_empty());
    }
}
