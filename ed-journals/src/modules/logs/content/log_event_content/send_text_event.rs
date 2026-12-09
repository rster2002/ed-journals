use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct SendTextEvent {
    pub to: String,
    pub message: String,
    pub sent: bool,
}
