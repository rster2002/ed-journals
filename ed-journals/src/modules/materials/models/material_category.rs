use std::fmt::{Display, Formatter};

use crate::materials::MaterialType;
use crate::modules::materials::Material;
use serde::Serialize;
use strum::EnumIter;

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

    // Used by Guardian and Thargoid data.
    Unknown,
}

impl MaterialCategory {
    /// Slice of materials in this category.
    pub fn materials(&self) -> &[Material] {
        self.into()
    }

    /// The type of material this category represents.
    pub fn material_type(&self) -> Option<MaterialType> {
        self.into()
    }

    /// Whether materials can be trader within this caregory.
    pub fn is_tradable(&self) -> bool {
        self.material_type().is_some()
    }
}

impl From<&Material> for MaterialCategory {
    fn from(value: &Material) -> Self {
        match value {
            Material::Carbon | Material::Vanadium | Material::Niobium | Material::Yttrium => {
                MaterialCategory::RawMaterials1
            }

            Material::Phosphorus
            | Material::Chromium
            | Material::Molybdenum
            | Material::Technetium => MaterialCategory::RawMaterials2,

            Material::Sulphur | Material::Manganese | Material::Cadmium | Material::Ruthenium => {
                MaterialCategory::RawMaterials3
            }

            Material::Iron | Material::Zinc | Material::Tin | Material::Selenium => {
                MaterialCategory::RawMaterials4
            }

            Material::Nickel | Material::Germanium | Material::Tungsten | Material::Tellurium => {
                MaterialCategory::RawMaterials5
            }

            Material::Rhenium | Material::Arsenic | Material::Mercury | Material::Polonium => {
                MaterialCategory::RawMaterials6
            }

            Material::Lead | Material::Zirconium | Material::Boron | Material::Antimony => {
                MaterialCategory::RawMaterials7
            }

            // Manufactured
            Material::ChemicalStorageUnits
            | Material::ChemicalProcessors
            | Material::ChemicalDistillery
            | Material::ChemicalManipulators
            | Material::PharmaceuticalIsolators => MaterialCategory::Chemical,

            Material::TemperedAlloys
            | Material::HeatResistantCeramics
            | Material::PrecipitatedAlloys
            | Material::ThermicAlloys
            | Material::MilitaryGradeAlloys => MaterialCategory::Thermic,

            Material::HeatConductionWiring
            | Material::HeatDispersionPlate
            | Material::HeatExchangers
            | Material::HeatVanes
            | Material::ProtoHeatRadiators => MaterialCategory::Heat,

            Material::BasicConductors
            | Material::ConductiveComponents
            | Material::ConductiveCeramics
            | Material::ConductivePolymers
            | Material::BiotechConductors => MaterialCategory::Conductive,

            Material::MechanicalScrap
            | Material::MechanicalEquipment
            | Material::MechanicalComponents
            | Material::ConfigurableComponents
            | Material::ImprovisedComponents => MaterialCategory::MechanicalComponents,

            Material::GridResistors
            | Material::HybridCapacitors
            | Material::ElectrochemicalArrays
            | Material::PolymerCapacitors
            | Material::MilitarySupercapacitors => MaterialCategory::Capacitors,

            Material::WornShieldEmitters
            | Material::ShieldEmitters
            | Material::ShieldingSensors
            | Material::CompoundShielding
            | Material::ImperialShielding => MaterialCategory::Shielding,

            Material::CompactComposites
            | Material::FilamentComposites
            | Material::HighDensityComposites
            | Material::ProprietaryComposites
            | Material::CoreDynamicsComposites => MaterialCategory::Composite,

            Material::CrystalShards
            | Material::FlawedFocusCrystals
            | Material::FocusCrystals
            | Material::RefinedFocusCrystals
            | Material::ExquisiteFocusCrystals => MaterialCategory::Crystal,

            Material::SalvagedAlloys
            | Material::GalvanisingAlloys
            | Material::PhaseAlloys
            | Material::ProtoLightAlloys
            | Material::ProtoRadiolicAlloys => MaterialCategory::Alloys,

            // Encoded
            Material::ExceptionScrambledEmissionData
            | Material::IrregularEmissionData
            | Material::UnexpectedEmissionData
            | Material::DecodedEmissionData
            | Material::AbnormalCompactEmissionData => MaterialCategory::EmissionData,

            Material::AtypicalDisruptedWakeEchoes
            | Material::AnomalousFSDTelemetry
            | Material::StrangeWakeSolutions
            | Material::EccentricHyperspaceTrajectories
            | Material::DataminedWakeExceptions => MaterialCategory::WakeScans,

            Material::DistortedShieldCycleRecordings
            | Material::InconsistentShieldSoakAnalysis
            | Material::UntypicalShieldScans
            | Material::AberrantShieldPatternAnalysis
            | Material::PeculiarShieldFrequencyData => MaterialCategory::ShieldData,

            Material::UnusualEncryptedFiles
            | Material::TaggedEncryptionCodes
            | Material::OpenSymmetricKeys
            | Material::AtypicalEncryptionArchives
            | Material::AdaptiveEncryptorsCapture => MaterialCategory::EncryptionFiles,

            Material::AnomalousBulkScanData
            | Material::UnidentifiedScanArchives
            | Material::ClassifiedScanDatabanks
            | Material::DivergentScanData
            | Material::ClassifiedScanFragment => MaterialCategory::DataArchives,

            Material::SpecializedLegacyFirmware
            | Material::ModifiedConsumerFirmware
            | Material::CrackedIndustrialFirmware
            | Material::SecurityFirmwarePatch
            | Material::ModifiedEmbeddedFirmware => MaterialCategory::EncodedFirmware,

            _ => MaterialCategory::Unknown,
        }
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

                MaterialCategory::Unknown => "Unknown",
            }
        )
    }
}
