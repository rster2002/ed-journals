use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct PowerplayVoteEvent {
    pub power: String,
    pub system: String,
    pub votes: u64,
}
