use std::fmt::{Display, Formatter};

use serde::Serialize;
use strum::EnumIter;
use crate::materials::MaterialType;
use crate::modules::materials::Material;

// TODO decide what to do with EnumIter
#[derive(Debug, EnumIter, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MaterialCategory {
    // Raw
    RawMaterials1,
    RawMaterials2,
    RawMaterials3,
    RawMaterials4,
    RawMaterials5,
    RawMaterials6,
    RawMaterials7,

    // Manufactured
    Chemical,
    Thermic,
    Heat,
    Conductive,
    MechanicalComponents,
    Capacitors,
    Shielding,
    Composite,
    Crystal,
    Alloys,

    // Encoded
    EmissionData,
    WakeScans,
    ShieldData,
    EncryptionFiles,
    DataArchives,
    EncodedFirmware,
}

impl MaterialCategory {
    pub fn materials(&self) -> &[Material] {
        self.into()
    }

    pub fn material_type(&self) -> MaterialType {
        self.into()
    }
}

impl Display for MaterialCategory {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                // Raw
                MaterialCategory::RawMaterials1 => "Raw Materials 1",
                MaterialCategory::RawMaterials2 => "Raw Materials 2",
                MaterialCategory::RawMaterials3 => "Raw Materials 3",
                MaterialCategory::RawMaterials4 => "Raw Materials 4",
                MaterialCategory::RawMaterials5 => "Raw Materials 5",
                MaterialCategory::RawMaterials6 => "Raw Materials 6",
                MaterialCategory::RawMaterials7 => "Raw Materials 7",

                // Manufactured
                MaterialCategory::Chemical => "Chemical",
                MaterialCategory::Thermic => "Thermic",
                MaterialCategory::Heat => "Heat",
                MaterialCategory::Conductive => "Conductive",
                MaterialCategory::MechanicalComponents => "Mechanical Components",
                MaterialCategory::Capacitors => "Capacitors",
                MaterialCategory::Shielding => "Shielding",
                MaterialCategory::Composite => "Composite",
                MaterialCategory::Crystal => "Crystal",
                MaterialCategory::Alloys => "Alloys",

                // Encoded
                MaterialCategory::EmissionData => "Emission Data",
                MaterialCategory::WakeScans => "Wake Scans",
                MaterialCategory::ShieldData => "Shield Data",
                MaterialCategory::EncryptionFiles => "Encryption Files",
                MaterialCategory::DataArchives => "Data Archives",
                MaterialCategory::EncodedFirmware => "Encoded Firmware",
            }
        )
    }
}
