//! Fired when the player collects a commodity.

use serde::{Deserialize, Serialize};

use crate::modules::trading::Commodity;

/// Fired when the player collects a commodity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct CollectCargoEvent {
    /// The commodify the player has collected.
    #[serde(rename = "Type")]
    pub kind: Commodity,

    /// The localized name of the commodity the player collected.
    #[serde(rename = "Type_Localised")]
    pub type_localized: Option<String>,

    /// Whether the collected commodity is considered stolen.
    pub stolen: bool,
}
