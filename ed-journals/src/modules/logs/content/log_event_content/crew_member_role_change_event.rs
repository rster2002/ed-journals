//! Fired whenever another player changes their own role.

use serde::{Deserialize, Serialize};

/// Fired whenever another player changes their own role.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct CrewMemberRoleChangeEvent {
    /// The CMDR name of the player that changed their role.
    pub crew: String,

    #[serde(default)]
    pub telepresence: bool,

    /// The new role of the player.
    pub role: CrewMemberRoleChangeEventRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CrewMemberRoleChangeEventRole {
    Idle,
    FireCon,
    FighterCon,
    OnFoot,
    Helm,
}
