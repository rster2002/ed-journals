use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::modules::ship::{ArmorModule, InternalType};
use crate::ship::ModuleRating;

/// The kind of internal module.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(not(feature = "allow-unknown"), non_exhaustive)]
pub enum InternalModule {
    #[serde(rename = "hyperdrive")]
    FrameShiftDrive,

    #[serde(rename = "hyperdrive_overcharge")]
    FrameShiftDriveOvercharged,

    #[serde(rename = "hyperdrive_overcharge_overchargebooster_mkii")]
    FrameShiftDriveOverchargedMkII,

    #[serde(rename = "powerplant")]
    PowerPlant,

    #[serde(rename = "modulereinforcement")]
    ModuleReinforcement,

    #[serde(rename = "guardianmodulereinforcement")]
    GuardianModuleReinforcement,

    #[serde(rename = "guardianhullreinforcement")]
    GuardianHullReinforcement,

    #[serde(rename = "guardianshieldreinforcement")]
    GuardianShieldReinforcement,

    #[serde(rename = "metaalloyhullreinforcement")]
    MetaAlloyHullReinforcement,

    #[serde(rename = "hullreinforcement")]
    HullReinforcement,

    #[serde(rename = "dockingcomputer_standard")]
    StandardDockingComputer,

    #[serde(rename = "dockingcomputer_advanced")]
    AdvancedDockingComputer,

    #[serde(rename = "dronecontrol_collection")]
    CollectorLimpetController,

    #[serde(rename = "dronecontrol_decontamination")]
    DecontaminationLimpetController,

    #[serde(rename = "dronecontrol_repair")]
    RepairLimpetController,

    #[serde(rename = "dronecontrol_prospector")]
    ProspectorLimpetController,

    #[serde(rename = "dronecontrol_fueltransfer")]
    FuelTransferLimpetController,

    #[serde(rename = "dronecontrol_recon")]
    ReconLimpetController,

    #[serde(rename = "dronecontrol_resourcesiphon")]
    HatchBreakerLimpetController,

    #[serde(rename = "dronecontrol_unkvesselresearch")]
    ResearchLimpetController,

    #[serde(rename = "multidronecontrol_mining")]
    MiningMultiLimpetController,

    /// Mk II Mining Multi-Limpet Controller, exclusive to Type-11 Prospector
    #[serde(rename = "multidronecontrol_miningv2")]
    MiningMultiLimpetControllerMkII,

    #[serde(rename = "multidronecontrol_xeno")]
    XenoMultiLimpetController,

    #[serde(rename = "multidronecontrol_rescue")]
    RescueMultiLimpetController,

    #[serde(rename = "multidronecontrol_operations")]
    OperationsMultiLimpetController,

    #[serde(rename = "multidronecontrol_universal")]
    UniversalMultiLimpetController,

    #[serde(rename = "expmodulestabiliser")]
    ExperimentalWeaponStabilizer,

    #[serde(rename = "cargorack")]
    CargoRack,

    #[serde(rename = "largecargorack")]
    MkIICargoRack,

    #[serde(rename = "corrosionproofcargorack")]
    AntiCorrosionCargoRack,

    #[serde(rename = "supercruiseassist")]
    SupercruiseAssist,

    #[serde(rename = "engine")]
    Thrusters,

    #[serde(rename = "engine_fast")]
    EnhancedPerformanceThrusters,

    #[serde(rename = "mkiiagileboost_engine")]
    MkIIAgileBoostThrusters,

    #[serde(rename = "engine_gravityoptimised_mkii")]
    GravityOptimisedThrustersMkII,

    #[serde(rename = "fuelscoop")]
    FuelScoop,

    #[serde(rename = "lifesupport")]
    LifeSupport,

    #[serde(rename = "shieldgenerator")]
    ShieldGenerator,

    #[serde(rename = "shieldgenerator_fast")]
    BiWeaveShieldGenerator,

    #[serde(rename = "shieldgenerator_strong")]
    PrismaticShieldGenerator,

    #[serde(rename = "shieldcellbank")]
    ShieldCellBank,

    #[serde(rename = "guardianfsdbooster")]
    GuardianFSDBooster,

    #[serde(rename = "detailedsurfacescanner")]
    DetailedSurfaceScanner,

    #[serde(rename = "buggybay")]
    PlanetaryVehicleHangar,

    #[serde(rename = "largebuggybay")]
    LargePlanetaryVehicleHangar,

    #[serde(rename = "mkiilargebuggybay")]
    MkIILargePlanetaryVehicleHangar,

    #[serde(rename = "powerdistributor")]
    PowerDistributor,

    #[serde(rename = "sensors")]
    Sensors,

    #[serde(rename = "repairer")]
    AFMU,

    #[serde(rename = "fighterbay")]
    FighterHangar,

    #[serde(rename = "fighterbaymk2")]
    MkIIVesselHangar,

    #[serde(rename = "passengercabin")]
    PassengerCabin,

    #[serde(rename = "mkii_passengercabin")]
    MkIIPassengerCabin,

    #[serde(rename = "fueltank")]
    FuelTank,

    #[serde(rename = "fsdinterdictor")]
    FSDInterdictor,

    #[serde(rename = "planetapproachsuite_advanced", alias = "planetapproachsuite")]
    PlanetApproachSuite,

    #[serde(rename = "refinery")]
    Refinery,

    #[serde(rename = "guardianpowerplant")]
    GuardianHybridPowerPlant,

    #[serde(rename = "guardianpowerdistributor")]
    GuardianHybridPowerDistributor,

    #[serde(rename = "stellarbodydiscoveryscanner_standard")]
    BasicDiscoveryScanner,

    #[serde(rename = "stellarbodydiscoveryscanner_intermediate")]
    IntermediateDiscoveryScanner,

    #[serde(rename = "stellarbodydiscoveryscanner_advanced")]
    AdvancedDiscoveryScanner,

    #[serde(rename = "silentrunning_mkii")]
    EmissionsSinkStabiliser,

    #[serde(untagged)]
    Armor(ArmorModule),

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}

impl FromStr for InternalModule {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        serde_json::from_value(Value::String(dbg!(s.to_ascii_lowercase())))
    }
}

impl InternalModule {
    /// Returns whether the module is a core internal or an optional internal.
    pub fn internal_type(&self) -> InternalType {
        match self {
            InternalModule::FrameShiftDrive
            | InternalModule::FrameShiftDriveOvercharged
            | InternalModule::PowerPlant
            | InternalModule::GuardianHybridPowerPlant
            | InternalModule::Thrusters
            | InternalModule::EnhancedPerformanceThrusters
            | InternalModule::MkIIAgileBoostThrusters
            | InternalModule::GravityOptimisedThrustersMkII
            | InternalModule::PowerDistributor
            | InternalModule::GuardianHybridPowerDistributor
            | InternalModule::LifeSupport
            | InternalModule::PlanetApproachSuite
            | InternalModule::BasicDiscoveryScanner
            | InternalModule::IntermediateDiscoveryScanner
            | InternalModule::AdvancedDiscoveryScanner
            | InternalModule::Sensors
            | InternalModule::Armor(_) => InternalType::Core,

            _ => InternalType::Optional,
        }
    }

    /// Returns true if the module is a core internal like engines or powerplant.
    pub fn is_core(&self) -> bool {
        matches!(self.internal_type(), InternalType::Core)
    }

    /// Returns true if the module is an optional internal like AFMUs and shield generators.
    pub fn is_optional(&self) -> bool {
        matches!(self.internal_type(), InternalType::Optional)
    }

    /// Whether the module is an armor module.
    pub fn is_armor(&self) -> bool {
        matches!(self, InternalModule::Armor(_))
    }

    /// Whether the module is a module that is unlocked through powerplay.
    pub fn is_powerplay_module(&self) -> bool {
        matches!(self, InternalModule::PrismaticShieldGenerator)
    }

    /// Whether the module is a module that is unlocked using guardian parts at a guardian
    /// technology broker.
    pub fn is_guardian_module(&self) -> bool {
        matches!(
            self,
            InternalModule::GuardianHybridPowerDistributor
                | InternalModule::GuardianHybridPowerPlant
                | InternalModule::GuardianModuleReinforcement
                | InternalModule::GuardianFSDBooster
                | InternalModule::GuardianHullReinforcement
                | InternalModule::GuardianShieldReinforcement
        )
    }

    pub(crate) fn special_ratings(
        &self,
        size: u8,
        grade: Option<&ModuleRating>,
    ) -> Option<ModuleRating> {
        Some(match (self, size, grade) {
            (InternalModule::IntermediateDiscoveryScanner, _, _) => ModuleRating::D,
            (InternalModule::AdvancedDiscoveryScanner, _, _) => ModuleRating::C,
            (InternalModule::PlanetaryVehicleHangar, _, Some(ModuleRating::E)) => ModuleRating::H,
            (InternalModule::PlanetaryVehicleHangar, _, Some(ModuleRating::D)) => ModuleRating::G,
            (InternalModule::LargePlanetaryVehicleHangar, _, _) => ModuleRating::F,
            (InternalModule::MkIILargePlanetaryVehicleHangar, _, _) => ModuleRating::F,
            (InternalModule::PlanetApproachSuite, _, _) => ModuleRating::I,
            (InternalModule::AntiCorrosionCargoRack, _, Some(ModuleRating::D)) => ModuleRating::F,
            (InternalModule::MkIICargoRack, _, _) => ModuleRating::D,
            (InternalModule::FighterHangar, _, _) => ModuleRating::D,
            (InternalModule::MkIIVesselHangar, _, _) => ModuleRating::D,
            (InternalModule::GuardianFSDBooster, _, _) => ModuleRating::H,
            (InternalModule::GuardianHybridPowerDistributor, _, _) => ModuleRating::A,
            (InternalModule::GuardianHybridPowerPlant, _, _) => ModuleRating::A,
            (InternalModule::ExperimentalWeaponStabilizer, _, _) => ModuleRating::F,
            (InternalModule::MiningMultiLimpetControllerMkII, _, _) => ModuleRating::A,
            (InternalModule::StandardDockingComputer, _, _) => ModuleRating::E,
            (InternalModule::BasicDiscoveryScanner, _, _) => ModuleRating::E,
            (InternalModule::HatchBreakerLimpetController, _, None) => ModuleRating::I,
            (InternalModule::MkIIPassengerCabin, _, Some(ModuleRating::E)) => ModuleRating::D,
            (InternalModule::MkIIPassengerCabin, _, Some(ModuleRating::D)) => ModuleRating::C,
            (InternalModule::EmissionsSinkStabiliser, _, _) => ModuleRating::F,
            (_, _, _) => return None,
        })
    }
}

impl Display for InternalModule {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                InternalModule::AFMU => "Auto Field-Maintenance Unit",
                InternalModule::AdvancedDockingComputer => "Advanced Docking Computer",
                InternalModule::AntiCorrosionCargoRack => "Anti-Corrosion Cargo Rack",
                InternalModule::BiWeaveShieldGenerator => "Bi-Weave Shield Generator",
                InternalModule::CargoRack => "Cargo Rack",
                InternalModule::MkIICargoRack => "Mk II Cargo Rack",
                InternalModule::CollectorLimpetController => "Collector Limpet Controller",
                InternalModule::DetailedSurfaceScanner => "Detailed Surface Scanner",
                InternalModule::FSDInterdictor => "FSD Interdictor",
                InternalModule::FighterHangar => "Fighter Hangar",
                InternalModule::MkIIVesselHangar => "Mk II Vessel Hangar",
                InternalModule::FrameShiftDrive => "Frame Shift Drive",
                InternalModule::FuelScoop => "Fuel Scoop",
                InternalModule::FuelTank => "Fuel Tank",
                InternalModule::GuardianFSDBooster => "Guardian FSD Booster",
                InternalModule::GuardianModuleReinforcement => "Guardian Module Reinforcement",
                InternalModule::GuardianShieldReinforcement => "Guardian Shield Reinforcement",
                InternalModule::HullReinforcement => "Hull Reinforcement",
                InternalModule::LifeSupport => "Life Support",
                InternalModule::MiningMultiLimpetController => "Mining Multi-Limpet Controller",
                InternalModule::MiningMultiLimpetControllerMkII =>
                    "Mk II Mining Multi-Limpet Controller",
                InternalModule::ModuleReinforcement => "Module Reinforcement",
                InternalModule::PassengerCabin => "Passenger Cabin",
                InternalModule::MkIIPassengerCabin => "Mk II Passenger Cabin",
                InternalModule::PlanetApproachSuite => "Planet Approach Suite",
                InternalModule::PlanetaryVehicleHangar => "Planetary Vehicle Hangar",
                InternalModule::LargePlanetaryVehicleHangar => "Large Planetary Vehicle Hangar",
                InternalModule::MkIILargePlanetaryVehicleHangar =>
                    "Mk II Large Planetary Vehicle Hangar",
                InternalModule::PowerDistributor => "Power Distributor",
                InternalModule::PowerPlant => "Power Plant",
                InternalModule::ProspectorLimpetController => "Prospector Limpet Controller",
                InternalModule::Refinery => "Refinery",
                InternalModule::RepairLimpetController => "Repair Limpet Controller",
                InternalModule::RescueMultiLimpetController => "Rescue Limpet Controller",
                InternalModule::Sensors => "Sensors",
                InternalModule::ShieldCellBank => "Shield Cell Bank",
                InternalModule::ShieldGenerator => "Shield Generator",
                InternalModule::SupercruiseAssist => "Supercruise Assist",
                InternalModule::Thrusters => "Thrusters",
                InternalModule::MkIIAgileBoostThrusters => "Mk II Agile Boost Thrusters",
                InternalModule::XenoMultiLimpetController => "Xeno Limpet Controller",
                InternalModule::Armor(armor) => return write!(f, "{}", armor.rating),
                InternalModule::FrameShiftDriveOvercharged => "Frame Shift Drive (SCO)",
                InternalModule::FrameShiftDriveOverchargedMkII =>
                    "Mk II Supercharge Optimised Frame Shift Drive",
                InternalModule::GuardianHullReinforcement => "Guardian Hull Reinforcement Package",
                InternalModule::MetaAlloyHullReinforcement =>
                    "Meta Alloy Hull Reinforcement Package",
                InternalModule::StandardDockingComputer => "Standard Docking Computer",
                InternalModule::DecontaminationLimpetController =>
                    "Decontamination Limpet Controller",
                InternalModule::FuelTransferLimpetController => "Fuel Transfer Limpet Controller",
                InternalModule::ReconLimpetController => "Recon Limpet Controller",
                InternalModule::HatchBreakerLimpetController => "Hatch Breaker Limpet Controller",
                InternalModule::OperationsMultiLimpetController =>
                    "Operations Multi Limpet Controller",
                InternalModule::ExperimentalWeaponStabilizer => "Experimental Weapon Stabilizer",
                InternalModule::PrismaticShieldGenerator => "Prismatic Shield Generator",
                InternalModule::GuardianHybridPowerPlant => "Guardian Hybrid Power Plant",
                InternalModule::GuardianHybridPowerDistributor =>
                    "Guardian Hybrid Power Distributor",
                InternalModule::ResearchLimpetController => "Research Limpet Controller",
                InternalModule::UniversalMultiLimpetController =>
                    "Universal Multi Limpet Controller",
                InternalModule::EnhancedPerformanceThrusters => "Enhanced Performance Thrusters",
                InternalModule::GravityOptimisedThrustersMkII =>
                    "Mk II Gravity Optimised Thrusters",
                InternalModule::BasicDiscoveryScanner => "Basic Discovery Scanner",
                InternalModule::IntermediateDiscoveryScanner => "Intermediate Discovery Scanner",
                InternalModule::AdvancedDiscoveryScanner => "Advanced Discovery Scanner",
                InternalModule::EmissionsSinkStabiliser => "Emissions Sink Stabiliser",

                #[cfg(feature = "allow-unknown")]
                InternalModule::Unknown(unknown) => return write!(f, "Unknown module: {unknown}"),
            }
        )
    }
}
