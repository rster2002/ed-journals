use serde::{Deserialize, Serialize};

/// The given service the event is for.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CarrierCrewRole {
    Captain,
    CarrierFuel,
    Refuel,
    Repair,
    Rearm,
    Shipyard,

    #[serde(rename = "Commodities")]
    Market,

    BlackMarket,

    #[serde(rename = "Exploration")]
    UniversalCartographers,
    VistaGenomics,
    PioneerSupplies,
    Bartender,
    Outfitting,

    #[serde(rename = "VoucherRedemption")]
    RedemptionOffice,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}
