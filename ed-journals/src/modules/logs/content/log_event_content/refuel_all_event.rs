use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub struct RefuelAllEvent {
    pub cost: u64,
    pub amount: f32,
}
