use serde::{Deserialize, Serialize};

use crate::modules::exobiology::{Genus, Species, Variant};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct ScanOrganicEvent {
    /// Possible values seem to be "Sample", "Analyze", "Log". It seems that the first scan for
    /// a bio species uses `Log`, then the second scan uses `Sample` The third one logs one `Sample`
    /// entry and immediately followed with `Analyze`. The contents seem to be the same.
    pub scan_type: ScanOrganicEventScanType,
    pub genus: Genus,

    #[serde(rename = "Genus_Localised")]
    pub genus_localized: Option<String>,

    pub species: Species,

    #[serde(rename = "Species_Localised")]
    pub species_localized: Option<String>,

    pub variant: Option<Variant>,

    #[serde(rename = "Variant_Localised")]
    pub variant_localized: Option<String>,

    pub system_address: u64,
    pub body: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "PascalCase")]
pub enum ScanOrganicEventScanType {
    /// Fired only for the first sample in the sequence.
    Log,

    /// Fired for the second **and** the last sample in the sequence.
    Sample,

    /// Fired only for the last sample in the sequence **after** an event with the `Sample`
    /// variant.
    Analyse,
}
