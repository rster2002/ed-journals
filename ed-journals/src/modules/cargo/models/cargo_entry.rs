use serde::{Deserialize, Serialize};

use crate::modules::trading::Commodity;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct CargoEntry {
    pub name: Commodity,
    pub count: u16,
    pub stolen: u16,
}
