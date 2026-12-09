use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct SquadronStartupEvent {
    pub squadron_name: String,
    pub current_rank: u8,
}
