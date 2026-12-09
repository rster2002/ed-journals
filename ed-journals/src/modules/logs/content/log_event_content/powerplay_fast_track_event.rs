use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct PowerplayFastTrackEvent {
    pub power: String,
    pub cost: u64,
}
