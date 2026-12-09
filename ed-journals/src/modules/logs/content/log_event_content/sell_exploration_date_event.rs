use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct SellExplorationDataEvent {
    pub systems: Vec<String>,
    pub discovered: Vec<String>,
    pub base_value: u64,
    pub bonus: u64,
    pub total_earnings: u64,
}
