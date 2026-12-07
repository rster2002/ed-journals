//! Fired whenever another player leaves the multi-crew session.

use serde::{Deserialize, Serialize};

/// Fired whenever another player leaves the multi-crew session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct CrewMemberQuitsEvent {
    /// The CMDR name of the player that left the session.
    pub crew: String,

    #[serde(default)]
    pub telepresence: bool,
}
