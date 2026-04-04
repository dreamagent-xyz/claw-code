use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    facts: HashMap<String, String>,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            facts: HashMap::new(),
        }
    }

    pub fn add_fact(&mut self, key: String, value: String) {
        self.facts.insert(key, value);
    }

    pub fn get_fact(&self, key: &str) -> Option<&String> {
        self.facts.get(key)
    }

    pub fn list_facts(&self) -> Vec<(String, String)> {
        self.facts
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}
