use serde::{Deserialize, Serialize};

use crate::modules::materials::Material;
use crate::modules::odyssey::Item;

/// In some cases, the game emits events that refer to materials, but can also contain Odyssey
/// items. If that is the case, this model will be used instead.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(untagged)]
pub enum MixedMaterial {
    ShipMaterial(Material),
    OdysseyMaterial(Item),
}
