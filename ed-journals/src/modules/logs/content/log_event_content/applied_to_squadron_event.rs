//! Fired when the player applies to a squadron.

use serde::{Deserialize, Serialize};

/// Fired when the player applies to a squadron.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct AppliedToSquadronEvent {
    /// The name of the squadron the player applied to.
    pub squadron_name: String,
}
