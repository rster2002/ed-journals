//! Fired when the owner of a squadron disbands a squadron.

use serde::{Deserialize, Serialize};

/// Fired when the owner of a squadron disbands a squadron.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct DisbandedSquadronEvent {
    /// The name of the squadron that was disbanded.
    pub squadron_name: String,
}
