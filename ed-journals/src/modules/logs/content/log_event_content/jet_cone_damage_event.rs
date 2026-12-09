//! Fired when a module receives damage from a jet cone.

use serde::{Deserialize, Serialize};

use crate::modules::ship::ShipModule;

/// Fired when a module receives damage from a jet cone.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct JetConeDamageEvent {
    /// The kind of module that was damaged.
    pub module: ShipModule,
}
