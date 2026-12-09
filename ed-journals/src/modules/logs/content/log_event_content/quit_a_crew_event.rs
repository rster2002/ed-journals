//! Fired when the current player leaves a multi-crew session.

use serde::{Deserialize, Serialize};

/// Fired when the current player leaves a multi-crew session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct QuitACrewEvent {
    /// The CMDR name of the player that is hosting the multi-crew session.
    pub captain: String,

    #[serde(default)]
    pub telepresence: bool,
}
