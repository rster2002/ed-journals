//! Fired when the player collects an engineering material.

use crate::materials::{Material, MaterialType};
use serde::{Deserialize, Serialize};

/// Fired when the player collects an engineering material.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct MaterialCollectedEvent {
    /// The kind of material collected.
    pub name: Material,

    /// The category the material belongs to.
    pub category: MaterialType,

    /// The amount of the given material collected.
    pub count: u16,
}
