use serde::{Deserialize, Serialize};

use crate::modules::odyssey::{Item, ItemCategory};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct TransferMicroResourcesEvent {
    pub transfers: Vec<TransferMicroResourcesEventTransfer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct TransferMicroResourcesEventTransfer {
    pub name: Item,

    #[serde(rename = "Name_Localised")]
    pub name_localized: Option<String>,
    pub category: ItemCategory,
    pub count: u16,
    pub direction: TransferMicroResourcesEventTransferDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TransferMicroResourcesEventTransferDirection {
    ToBackpack,
    // TODO the other way -_-
}
