use serde::{Deserialize, Serialize};

use crate::modules::ship::ShipType;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct ShipyardNewEvent {
    pub ship_type: ShipType,

    #[serde(rename = "ShipType_Localised")]
    pub ship_type_localized: Option<String>,

    #[serde(rename = "NewShipID")]
    pub new_ship_id: u64,
}
