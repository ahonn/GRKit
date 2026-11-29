//! The module settings of `GET /v1/params/modules` and their changes.
//!
//! The camera describes its modules: the app has no list of modules,
//! settings, or values. A reader skips what it cannot read, so a later GRKit
//! with new fields, settings, values, or modules still reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::tolerant::{number_entries, readable_items};

/// The answer of `GET /v1/params/modules` and of a change of the order or
/// the layout, in ADJ order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModulesState {
    pub revision: u64,
    /// GRKit runs: neither its switch nor the mode dial stops the modules.
    #[serde(default = "running")]
    pub grkit_enabled: bool,
    /// A camera with a monochrome sensor, which has no color-only module.
    pub monochrome: bool,
    /// What runs now. A camera that does not report it has each feature.
    pub features: Option<ModuleFeatures>,
    #[serde(deserialize_with = "readable_items")]
    pub modules: Vec<ModuleState>,
    /// The most modules in the ADJ toolbar, from a GRKit that takes a whole
    /// layout.
    pub toolbar_max: Option<usize>,
}

fn running() -> bool {
    true
}

/// The features of GRKit that have a tab of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleFeatures {
    pub looks: bool,
    pub recipes: bool,
}

/// One module of the state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModuleState {
    pub id: String,
    pub enabled: bool,
    pub status: ModuleStatus,
    /// The person's own module, which only a card reader manages.
    pub custom: bool,
    pub place: ModulePlace,
    pub orderable: bool,
    /// MENU > ADJ Order lists it: the layout of ADJ places it.
    pub placeable: bool,
    /// The value of each setting, by its key.
    #[serde(deserialize_with = "number_entries")]
    pub values: BTreeMap<String, i64>,
    /// The values that ADJ does not show.
    #[serde(deserialize_with = "readable_items")]
    pub hidden_values: Vec<i64>,
    /// The order of the values in ADJ, for a module whose values have one.
    #[serde(deserialize_with = "readable_items")]
    pub value_order: Vec<i64>,
}

/// What a module does in this start of the camera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleStatus {
    #[default]
    Running,
    /// The GRKit switch or the mode dial stops it.
    Stopped,
    /// Safe mode kept it out of this start.
    Safe,
    /// It did not load.
    Failed,
    /// A status that a later service reports.
    #[serde(other)]
    Unknown,
}

/// Where ADJ shows a module: in its toolbar, in the GRK root, or not. A
/// place that a later service reports reads as the root.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModulePlace {
    Toolbar,
    Hidden,
    #[default]
    #[serde(other)]
    Root,
}

impl ModulePlace {
    pub const ALL: [ModulePlace; 3] =
        [ModulePlace::Toolbar, ModulePlace::Root, ModulePlace::Hidden];
}

/// The answer of `PATCH /v1/params/modules/<id>`: the module as the camera
/// has it after the change, and the revision of the state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModulePatchAnswer {
    #[serde(flatten)]
    pub module: ModuleState,
    #[serde(default)]
    pub revision: u64,
}

/// The body of `PATCH /v1/params/modules/<id>`: only the parts that are set
/// change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModulePatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// New values, by the key of their setting.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, i64>,
    /// The values that ADJ does not show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_values: Option<Vec<i64>>,
    /// The order of the values in ADJ, for a module whose values have one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_order: Option<Vec<i64>>,
}

impl ModulePatch {
    pub fn enabled(enabled: bool) -> Self {
        Self {
            enabled: Some(enabled),
            ..Self::default()
        }
    }

    pub fn value(key: &str, value: i64) -> Self {
        Self {
            values: BTreeMap::from([(key.to_owned(), value)]),
            ..Self::default()
        }
    }

    /// Which values ADJ shows, and their order when it has one.
    pub fn options(hidden: Vec<i64>, order: Option<Vec<i64>>) -> Self {
        Self {
            hidden_values: Some(hidden),
            value_order: order,
            ..Self::default()
        }
    }
}

/// The body of `PUT /v1/params/modules/order`: the orderable modules in
/// their new ADJ order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleOrder {
    pub modules: Vec<String>,
}

/// The placeable modules by place, each in ADJ order: the body of
/// `PUT /v1/params/modules/layout`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleLayout {
    pub toolbar: Vec<String>,
    pub root: Vec<String>,
    pub hidden: Vec<String>,
}

impl ModuleLayout {
    pub fn ids(&self, place: ModulePlace) -> &Vec<String> {
        match place {
            ModulePlace::Toolbar => &self.toolbar,
            ModulePlace::Root => &self.root,
            ModulePlace::Hidden => &self.hidden,
        }
    }

    pub fn ids_mut(&mut self, place: ModulePlace) -> &mut Vec<String> {
        match place {
            ModulePlace::Toolbar => &mut self.toolbar,
            ModulePlace::Root => &mut self.root,
            ModulePlace::Hidden => &mut self.hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_state_of_a_later_service_still_reads() {
        let body = json!({"revision": 3, "toolbarMax": 4, "modules": [
            {"id": "A", "status": "later", "place": "later", "values": {"k": 1, "x": "y"},
             "hiddenValues": [1, "y"]},
            "a module this reader cannot read"
        ]});
        let state: ModulesState = serde_json::from_value(body).unwrap();
        assert!(state.grkit_enabled);
        let module = &state.modules[..];
        assert_eq!(module.len(), 1);
        assert_eq!(
            (module[0].status, module[0].place),
            (ModuleStatus::Unknown, ModulePlace::Root)
        );
        assert_eq!(module[0].values, BTreeMap::from([("k".to_owned(), 1)]));
        assert_eq!(module[0].hidden_values, [1]);
    }
}
