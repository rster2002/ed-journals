use serde::{Deserialize, Serialize};

use crate::modules::ship::SRVType;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct SRVDestroyedEvent {
    #[serde(rename = "ID")]
    pub id: u8,

    #[serde(rename = "SRVType")]
    pub srv_type: SRVType,

    #[serde(rename = "SRVType_Localised")]
    pub srv_localized: Option<String>,
}
