//! Scenarios: the asset of every element in each of the three states, and the changes between them.

use std::collections::HashMap;

use serde::Deserialize;

use crate::{assets::AssetId, board::Element};

#[derive(Deserialize)]
pub struct ScenarioFile {
    pub scenarios: Vec<ScenarioData>,
}

#[derive(Deserialize)]
pub struct ScenarioData {
    pub key: String,
    pub name: String,
    pub states: HashMap<String, String>,
}

/// A new asset for one element (index in `board.elements`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub element: usize,
    pub asset: AssetId,
}

pub struct Scenarios {
    /// Text shown to the user, e.g. "Scenario 1 (F2)".
    pub labels: Vec<String>,
    /// `assets[scenario][element]`
    pub assets: Vec<Vec<AssetId>>,
    /// `changes[from][to]`, computed once so that a switch neither searches nor allocates.
    changes: Vec<Vec<Vec<Change>>>,
}

impl Scenarios {
    pub fn new(
        file: &ScenarioFile,
        elements: &[Element],
        asset_id: impl Fn(&str) -> Result<AssetId, String>,
    ) -> Result<Self, String> {
        let mut assets = Vec::new();
        for scenario in &file.scenarios {
            if let Some(id) = scenario.states.keys().find(|id| !elements.iter().any(|e| e.id == **id)) {
                return Err(format!("{}: unknown element {id}", scenario.name));
            }
            let resolved = elements.iter().map(|e| asset_id(scenario.states.get(&e.id).unwrap_or(&e.asset)));
            assets.push(resolved.collect::<Result<Vec<_>, _>>()?);
        }
        let changes = assets.iter().map(|a| assets.iter().map(|b| diff(a, b)).collect()).collect();
        let labels = file.scenarios.iter().map(|s| format!("{} ({})", s.name, s.key)).collect();
        Ok(Self { labels, assets, changes })
    }

    pub fn changes(&self, from: usize, to: usize) -> &[Change] {
        &self.changes[from][to]
    }
}

fn diff(from: &[AssetId], to: &[AssetId]) -> Vec<Change> {
    from.iter()
        .zip(to)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(element, (_, &asset))| Change { element, asset })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_lists_only_elements_that_change() {
        assert_eq!(diff(&[1, 2, 3], &[1, 5, 3]), [Change { element: 1, asset: 5 }]);
        assert!(diff(&[1, 2], &[1, 2]).is_empty());
    }

    #[test]
    fn missing_state_means_default_asset() {
        let elements =
            [("a", "off"), ("b", "off")].map(|(id, asset)| Element { id: id.into(), asset: asset.into() });
        let file: ScenarioFile = serde_json::from_str(
            r#"{"scenarios": [{"key": "F2", "name": "1", "states": {}},
                              {"key": "F3", "name": "2", "states": {"a": "on"}},
                              {"key": "F4", "name": "3", "states": {"b": "on"}}]}"#,
        )
        .unwrap();
        let ids = |name: &str| Ok(if name == "on" { 1 } else { 0 });
        let s = Scenarios::new(&file, &elements, ids).unwrap();
        assert_eq!(s.changes(0, 1), [Change { element: 0, asset: 1 }]);
        // From 2 to 3: "a" goes back to its default, "b" changes.
        assert_eq!(s.changes(1, 2), [Change { element: 0, asset: 0 }, Change { element: 1, asset: 1 }]);
    }
}
