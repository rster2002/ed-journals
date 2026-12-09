use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct UnderAttackEvent {
    // TODO when is this empty?
    pub target: Option<UnderAttackEventTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub enum UnderAttackEventTarget {
    You,
    Fighter,
    Mothership,
}
