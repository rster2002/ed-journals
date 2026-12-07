use serde::{Deserialize, Serialize};

/// Information about a current conflict or war in a system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct Conflict {
    /// The kind of conflict that is happening.
    pub war_type: ConflictWarType,

    /// The current status of the conflict.
    pub status: ConflictStatus,

    /// One of the factions that are part of the conflict.
    pub faction_1: ConflictFaction,

    /// The second one the factions that are part of the conflict.
    pub faction_2: ConflictFaction,
}

/// The kind of conflict.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "PascalCase")]
pub enum ConflictWarType {
    #[serde(rename = "election")]
    Election,

    #[serde(rename = "civilwar")]
    CivilWar,

    #[serde(rename = "war")]
    War,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}

/// The status of a given conflict.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum ConflictStatus {
    #[serde(rename = "")]
    None,

    Pending,
    Active,
}

/// Information about the participating faction in a conflict.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct ConflictFaction {
    /// The name of the faction participating in a conflict.
    pub name: String,

    /// The name of the asset that is at stake in the conflict.
    pub stake: String,

    /// The number of days the faction has won in the conflict.
    pub won_days: u32,
}

#[cfg(test)]
mod tests {
    use crate::civilization::{ConflictStatus, ConflictWarType};

    #[test]
    fn conflict_war_type_orders_where_war_is_greatest() {
        assert!(ConflictWarType::War > ConflictWarType::CivilWar);
        assert!(ConflictWarType::CivilWar > ConflictWarType::Election);
    }

    #[test]
    fn conflict_status_orders_where_active_conflict_is_greatest() {
        assert!(ConflictStatus::Active > ConflictStatus::Pending);
        assert!(ConflictStatus::Pending > ConflictStatus::None);
    }
}
