//! Visual states. A scenario is resolved to one asset per element; switching yields only the differences.

use crate::board::Board;
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

#[derive(Deserialize)]
struct ScenarioFile {
    scenarios: Vec<RawScenario>,
}

#[derive(Deserialize)]
struct RawScenario {
    name: String,
    states: HashMap<String, String>,
}

/// Index into `Scenarios::assets`.
pub type AssetId = u16;

pub struct Scenario {
    pub name: String,
    /// The asset of every element, in the order of `Board::elements`.
    pub states: Vec<AssetId>,
}

pub struct Scenarios {
    /// Every asset name that some element takes in some scenario.
    pub assets: Vec<String>,
    pub list: Vec<Scenario>,
}

impl Scenarios {
    pub fn load(shared: &Path, board: &Board) -> Result<Self, String> {
        let path = shared.join("scenarios.json");
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&json, board).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn parse(json: &str, board: &Board) -> Result<Self, String> {
        let file: ScenarioFile = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut assets: Vec<String> = Vec::new();
        let mut intern = |name: &str| -> AssetId {
            let found = assets.iter().position(|a| a == name);
            found.unwrap_or_else(|| {
                assets.push(name.to_owned());
                assets.len() - 1
            }) as AssetId
        };
        let defaults: Vec<_> = board.elements.iter().map(|e| intern(&e.asset)).collect();
        let index = board.element_index();
        let mut list = Vec::new();
        for raw in file.scenarios {
            let mut states = defaults.clone();
            for (id, asset) in &raw.states {
                let element = *index
                    .get(id.as_str())
                    .ok_or_else(|| format!("{}: unknown element {id}", raw.name))?;
                states[element] = intern(asset);
            }
            list.push(Scenario {
                name: raw.name,
                states,
            });
        }
        if list.is_empty() {
            return Err("no scenarios".into());
        }
        Ok(Self { assets, list })
    }

    /// Elements whose asset differs between two scenarios, with the new asset.
    pub fn diff(&self, from: usize, to: usize) -> impl Iterator<Item = (usize, AssetId)> + '_ {
        let (from, to) = (&self.list[from].states, &self.list[to].states);
        let pairs = from.iter().zip(to).enumerate();
        pairs.filter_map(|(i, (a, b))| (a != b).then_some((i, *b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> (Board, Scenarios) {
        let board = Board::load(&crate::shared_dir()).unwrap();
        let scenarios = Scenarios::load(&crate::shared_dir(), &board).unwrap();
        (board, scenarios)
    }

    #[test]
    fn first_scenario_is_the_default_state() {
        let (board, s) = shared();
        assert_eq!(s.list.len(), 3);
        for (element, &asset) in board.elements.iter().zip(&s.list[0].states) {
            assert_eq!(element.asset, s.assets[asset as usize]);
        }
    }

    #[test]
    fn diff_is_minimal_and_complete() {
        let (_, s) = shared();
        for (from, to) in [(0, 1), (1, 2), (2, 0), (1, 1)] {
            let mut states = s.list[from].states.clone();
            for (element, asset) in s.diff(from, to) {
                assert_ne!(states[element], asset, "unchanged element reported");
                states[element] = asset;
            }
            assert_eq!(states, s.list[to].states);
        }
        assert_eq!(s.diff(1, 1).count(), 0);
    }

    #[test]
    fn unknown_elements_are_rejected() {
        let (board, _) = shared();
        let json = r#"{"scenarios": [{"name": "x", "states": {"no such id": "cdb-libero"}}]}"#;
        assert!(Scenarios::parse(json, &board).is_err());
    }
}
