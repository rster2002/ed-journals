use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;

use lazy_static::lazy_static;
use regex::{Captures, Regex};
use serde::Serialize;
use thiserror::Error;

use crate::from_str_deserialize_impl;
use crate::modules::ship::{
    HardpointClass, HardpointModule, HardpointMounting, HardpointSizeError, HardpointType,
    ModuleRating, ModuleRatingError,
};

pub mod hardpoint_module;
pub mod hardpoint_mounting;
pub mod hardpoint_size;
pub mod hardpoint_type;

/// Contains all the data related to hardpoints. This model is used for both full-sized hardpoint
/// modules and utility modules. Utility modules use [HardpointClass::Tiny] and full-sized modules
/// use the other sizes.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShipHardpointModule {
    /// The kind internal module, which can both be full-sized hardpoints and utility modules.
    pub module: HardpointModule,

    /// The mounting type the module used which dictate how aiming works. Utility modules always
    /// use [HardpointMounting::Turreted].
    pub mounting: HardpointMounting,

    /// The class (size) of the module.
    pub class: HardpointClass,

    /// The rating of the module.
    pub rating: ModuleRating,
}

#[derive(Debug, Error)]
pub enum ShipHardpointModuleError {
    #[error("Failed to parse hardpoint module: {0}")]
    FailedToParseHardpointModule(#[source] serde_json::Error),

    #[error("Failed to parse hardpoint mounting: {0}")]
    FailedToParseHardpointMounting(#[source] serde_json::Error),

    #[error("Failed to parse hardpoint size: {0}")]
    FailedToParseHardpointSize(#[from] HardpointSizeError),

    #[error("Failed to parse class number: {0}")]
    FailedToParseClassNumber(#[source] ParseIntError),

    #[error("Mounting type cannot be missing when the module size is not 'tiny'")]
    MissingMounting,

    #[error(transparent)]
    ModuleClassError(#[from] ModuleRatingError),

    #[error("Failed to parse ship hardpoint module: '{0}'")]
    FailedToParse(String),
}

lazy_static! {
    static ref GRADED_HARDPOINT_MODULE_REGEX: Regex = Regex::new(r#"^\$?[hH]pt_(\w+?)_[sS]ize(\d+)_[cC]lass(\d+)(_[nN]ame;)?$"#).unwrap();
    static ref HARDPOINT_MODULE_REGEX: Regex = Regex::new(r#"^\$?[hH]pt_(\w+?)(_([gG]imbal|[fF]ixed|[tT]urret))?_([tT]iny|[sS]mall|[mM]edium|[lL]arge|[hH]uge)(_[a-zA-Z0-9_]+?)?(_[nN]ame;)?$"#).unwrap();
    static ref SHORT_TINY_HARDPOINT_MODULE_REGEX: Regex = Regex::new(r#"^\$?[hH]pt_(\w+?)$"#).unwrap();
}

impl FromStr for ShipHardpointModule {
    type Err = ShipHardpointModuleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = GRADED_HARDPOINT_MODULE_REGEX.captures(s) {
            return Self::from_graded_hardpoint_captures(captures);
        }

        if let Some(captures) = HARDPOINT_MODULE_REGEX.captures(s) {
            return Self::from_hardpoint_captures(captures);
        }

        if let Some(captures) = SHORT_TINY_HARDPOINT_MODULE_REGEX.captures(s) {
            let module: HardpointModule = captures
                .get(1)
                .expect("Should have been captured already")
                .as_str()
                .parse()
                .map_err(ShipHardpointModuleError::FailedToParseHardpointModule)?;

            return Ok(ShipHardpointModule {
                class: HardpointClass::Tiny,
                mounting: HardpointMounting::Turreted,
                rating: Self::get_module_class(
                    &module,
                    &HardpointMounting::Turreted,
                    &HardpointClass::Tiny,
                ),
                module,
            });
        }

        Err(ShipHardpointModuleError::FailedToParse(s.to_string()))
    }
}

impl ShipHardpointModule {
    /// Returns whether the module is a full-sized hardpoint or a utility module.
    pub fn hardpoint_type(&self) -> HardpointType {
        self.module.hardpoint_type()
    }

    /// Whether the module is a full-sized hardpoint module.
    pub fn is_full_sized_module(&self) -> bool {
        self.module.is_full_sized()
    }

    /// Whether the module is a utility module.
    pub fn is_utility_module(&self) -> bool {
        self.module.is_utility()
    }

    /// Whether the module is a module that is unlocked through powerplay.
    pub fn is_powerplay_module(&self) -> bool {
        self.module.is_powerplay_module()
    }

    /// Whether the module is a module that is unlocked using guardian parts at a guardian
    /// technology broker.
    pub fn is_guardian_module(&self) -> bool {
        self.module.is_guardian_module()
    }

    fn from_graded_hardpoint_captures(
        captures: Captures,
    ) -> Result<ShipHardpointModule, ShipHardpointModuleError> {
        let module = captures
            .get(1)
            .expect("Should have been captured already")
            .as_str()
            .parse()
            .map_err(ShipHardpointModuleError::FailedToParseHardpointModule)?;

        let class = captures
            .get(3)
            .expect("Should have been captured already")
            .as_str()
            .parse::<u8>()
            .map_err(ShipHardpointModuleError::FailedToParseClassNumber)?
            .try_into()?;

        Ok(ShipHardpointModule {
            module,
            mounting: HardpointMounting::Turreted,
            class: HardpointClass::Tiny,
            rating: class,
        })
    }

    fn from_hardpoint_captures(
        captures: Captures,
    ) -> Result<ShipHardpointModule, ShipHardpointModuleError> {
        let module = captures
            .get(1)
            .expect("Should have been captured already")
            .as_str();

        let module_suffix = captures
            .get(5)
            .map(|capture| capture.as_str())
            .unwrap_or_default();

        let mut module = format!("{module}{module_suffix}")
            .parse()
            .map_err(ShipHardpointModuleError::FailedToParseHardpointModule)?;

        let class: HardpointClass = captures
            .get(4)
            .expect("Should have been captured already")
            .as_str()
            .parse()?;

        // Sometimes the mounting is missing when the size is 'tiny'
        let mounting = match captures.get(3) {
            Some(capture) => capture
                .as_str()
                .parse()
                .map_err(ShipHardpointModuleError::FailedToParseHardpointMounting),
            None => {
                if class.is_utility() {
                    Ok(HardpointMounting::Turreted)
                } else {
                    Err(ShipHardpointModuleError::MissingMounting)
                }
            }
        }?;

        // I once again ask: Why Frontier?!
        if module == HardpointModule::AXMultiCannon && mounting == HardpointMounting::Gimballed {
            module = HardpointModule::EnhancedAXMultiCannon;
        }

        let rating = Self::get_module_class(&module, &mounting, &class);

        Ok(ShipHardpointModule {
            module,
            mounting,
            rating,
            class,
        })
    }

    #[rustfmt::skip]
    fn get_module_class(
        module: &HardpointModule,
        mounting: &HardpointMounting,
        size: &HardpointClass,
    ) -> ModuleRating {
        match (&module, &mounting, &size) {
            // Pulse lasers
            (HardpointModule::PulseLaser, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::PulseLaser, HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::PulseLaser, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::PulseLaser, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::PulseLaser, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::PulseLaser, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::PulseDisruptorLaser, _, _) => ModuleRating::E,
            (HardpointModule::PulseLaser, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::D,
            (HardpointModule::PulseLaser, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::PulseLaser, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::F,
            (HardpointModule::PulseLaser, _, HardpointClass::Huge) => ModuleRating::A,

            // Burst lasers
            (HardpointModule::BurstLaser, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::BurstLaser, HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::BurstLaser, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::CytoscramblerBurstLaser, _, _) => ModuleRating::F,
            (HardpointModule::BurstLaser, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::BurstLaser, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::BurstLaser, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::BurstLaser, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::D,
            (HardpointModule::BurstLaser, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::BurstLaser, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::BurstLaser, _, HardpointClass::Huge) => ModuleRating::E,

            // Cannons
            (HardpointModule::Cannon, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::Cannon, HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::E,
            (HardpointModule::Cannon, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::Cannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::Cannon, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::Cannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::Cannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::Cannon, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::Cannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,
            (HardpointModule::Cannon, _, HardpointClass::Huge) => ModuleRating::B,

            // Concord cannon
            (HardpointModule::ConcordCannon, _, _) => ModuleRating::D,

            // Experimental
            (HardpointModule::RemoteReleaseFlakLauncher, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::RemoteReleaseFlechetteLauncher, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::EnzymeMissileRack, _, HardpointClass::Medium) => ModuleRating::B,

            // AX missile racks
            (HardpointModule::AXMissileRack, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::AXMissileRack, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::EnhancedAXMissileRack, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::EnhancedAXMissileRack, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::AXMissileRack, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::AXMissileRack, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::EnhancedAXMissileRack, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::B,
            (HardpointModule::EnhancedAXMissileRack, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,

            // AX multi-cannons
            (HardpointModule::AXMultiCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::AXMultiCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::AXMultiCannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::AXMultiCannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::B,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::EnhancedAXMultiCannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,

            // Guardian gauss cannons
            (HardpointModule::GuardianGaussCannon, _, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::GuardianGaussCannon, _, HardpointClass::Medium) => ModuleRating::B,

            // Guardian plasma chargers
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::GuardianPlasmaCharger, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,

            // Guardian shard cannons
            (HardpointModule::GuardianShardCannon, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::GuardianShardCannon, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::GuardianShardCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::A,
            (HardpointModule::GuardianShardCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::A,
            (HardpointModule::GuardianShardCannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::GuardianShardCannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,

            // Nanite torpedoes
            (HardpointModule::NaniteTorpedoPylon, _, HardpointClass::Medium) => ModuleRating::I,
            (HardpointModule::NaniteTorpedoPylon, _, HardpointClass::Large) => ModuleRating::I,

            // Shock cannons
            (HardpointModule::ShockCannon, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::ShockCannon, HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::E,
            (HardpointModule::ShockCannon, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::ShockCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::ShockCannon, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::ShockCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::ShockCannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::ShockCannon, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::ShockCannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,

            //  Fragment cannons
            (HardpointModule::FragmentCannon, _, HardpointClass::Small) => ModuleRating::E,
            (HardpointModule::FragmentCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::A,
            (HardpointModule::FragmentCannon, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::FragmentCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::FragmentCannon, _, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::PacifierFragCannon, _, _) => ModuleRating::C,

            // Mines
            (HardpointModule::MineLauncher, _, HardpointClass::Small) => ModuleRating::I,
            (HardpointModule::ShockMineLauncher, _, HardpointClass::Small) => ModuleRating::I,
            (HardpointModule::MineLauncher, _, HardpointClass::Medium) => ModuleRating::I,

            // Mining lasers
            (HardpointModule::MiningLaser, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::MiningLaser, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::AbrasionBlaster, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::AbrasionBlaster, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::MiningLanceBeamLaser, _, _) => ModuleRating::D,
            (HardpointModule::MiningLaser, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::MiningLaser, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::D,

            // Mining launchers
            (HardpointModule::DisplacementMissile, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::B,
            (HardpointModule::DisplacementMissile, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::B,
            (HardpointModule::DisplacementMissile, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::DisplacementMissile, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::SeismicCharge, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::SeismicCharge, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::SubSurfaceExtractionMissile, _, _) => ModuleRating::B,

            // Mining volley repeater
            (HardpointModule::MiningVolleyRepeater, _, _) => ModuleRating::C,

            // Missiles
            (HardpointModule::MissileRack, _, HardpointClass::Small) => ModuleRating::B,
            (HardpointModule::SeekerMissileRack, _, HardpointClass::Small) => ModuleRating::B,
            (HardpointModule::AdvancedMissileRack, _, HardpointClass::Small) => ModuleRating::B,
            (HardpointModule::MissileRack, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::SeekerMissileRack, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::AdvancedMissileRack, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::PackHoundMissileRack, _, _) => ModuleRating::B,
            (HardpointModule::RocketPropelledFSDDisruptor, _, _) => ModuleRating::B,
            (HardpointModule::MissileRack, _, HardpointClass::Large) => ModuleRating::A,
            (HardpointModule::SeekerMissileRack, _, HardpointClass::Large) => ModuleRating::A,

            // Multi-cannons
            (HardpointModule::MultiCannon, HardpointMounting::Fixed, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::MultiCannon, HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::MultiCannon, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::G,
            (HardpointModule::AdvancedMultiCannon, _, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::EnforcerCannon, _, _) => ModuleRating::F,
            (HardpointModule::MultiCannon, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::MultiCannon, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::MultiCannon, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::F,
            (HardpointModule::AdvancedMultiCannon, _, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::MultiCannon, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::MultiCannon, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::MultiCannon, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::E,
            (HardpointModule::MultiCannon, _, _) => ModuleRating::A,

            // Plasma accelerators
            (HardpointModule::PlasmaAccelerator, _, HardpointClass::Medium) => ModuleRating::C,
            (HardpointModule::PlasmaAccelerator, _, HardpointClass::Large) => ModuleRating::B,
            (HardpointModule::AdvancedPlasmaAccelerator, _, _) => ModuleRating::B,
            (HardpointModule::PlasmaAccelerator, _, HardpointClass::Huge) => ModuleRating::A,
            (HardpointModule::MkIIPlasmaShockAccelerator, _, HardpointClass::Large) => ModuleRating::B,

            // Beam lasers
            (HardpointModule::BeamLaser, HardpointMounting::Fixed | HardpointMounting::Gimballed, HardpointClass::Small) => ModuleRating::E,
            (HardpointModule::BeamLaser, HardpointMounting::Turreted, HardpointClass::Small) => ModuleRating::F,
            (HardpointModule::RetributorBeamLaser, _, _) => ModuleRating::E,
            (HardpointModule::BeamLaser, HardpointMounting::Fixed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::BeamLaser, HardpointMounting::Gimballed, HardpointClass::Medium) => ModuleRating::D,
            (HardpointModule::BeamLaser, HardpointMounting::Turreted, HardpointClass::Medium) => ModuleRating::E,
            (HardpointModule::BeamLaser, HardpointMounting::Fixed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::BeamLaser, HardpointMounting::Gimballed, HardpointClass::Large) => ModuleRating::C,
            (HardpointModule::BeamLaser, HardpointMounting::Turreted, HardpointClass::Large) => ModuleRating::D,
            (HardpointModule::BeamLaser, _, HardpointClass::Huge) => ModuleRating::A,

            // Rail guns
            (HardpointModule::RailGun, _, HardpointClass::Small) => ModuleRating::D,
            (HardpointModule::RailGun, _, HardpointClass::Medium) => ModuleRating::B,
            (HardpointModule::ImperialHammerRailGun, _, _) => ModuleRating::B,

            // Torpedoes
            (HardpointModule::TorpedoPylon, _, HardpointClass::Small) => ModuleRating::I,
            (HardpointModule::TorpedoPylon, _, HardpointClass::Medium) => ModuleRating::I,
            (HardpointModule::TorpedoPylon, _, HardpointClass::Large) => ModuleRating::I,

            // Chaff launchers
            (HardpointModule::ChaffLauncher, _, _) => ModuleRating::I,

            // ECMS
            (HardpointModule::ElectronicCountermeasures, _, _) => ModuleRating::F,

            // Experimental utilities
            (HardpointModule::EnhancedXenoScanner, _, _) => ModuleRating::C,
            (HardpointModule::PulseWaveXenoScanner, _, _) => ModuleRating::C,
            (HardpointModule::ShutdownFieldNeutralizer, _, _) => ModuleRating::F,
            (HardpointModule::ThargoidPulseNeutralizer, _, _) => ModuleRating::E,
            (HardpointModule::XenoScanner, _, _) => ModuleRating::E,

            // Heat sink launchers
            (HardpointModule::CausticSinkLauncher, _, _) => ModuleRating::I,
            (HardpointModule::HeatsinkLauncher, _, _) => ModuleRating::I,

            // Point defense
            (HardpointModule::PointDefenseTurret, _, _) => ModuleRating::I,

            // Scanner Scramblers
            (HardpointModule::ScannerScrambler, _, _) => ModuleRating::F,

            // FSD Destabilizers
            (HardpointModule::FSDDestabiliserMineLauncher, _, _) => ModuleRating::I,

            _ => ModuleRating::E,
        }
    }
}

from_str_deserialize_impl!(ShipHardpointModule);

impl Display for ShipHardpointModule {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if let HardpointClass::Tiny = self.class {
            return write!(f, "{}{} {}", self.class.size_nr(), self.rating, self.module);
        }

        write!(
            f,
            "{}{}/{} {}",
            self.class.size_nr(),
            self.rating,
            self.mounting,
            self.module
        )
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::modules::ship::{
        HardpointClass, HardpointModule, HardpointMounting, ModuleRating, ShipHardpointModule,
    };

    #[test]
    fn ship_hardpoint_module_test_cases_all_pass() {
        let test_cases = [
            (
                "$hpt_beamlaser_gimbal_medium_name;",
                ShipHardpointModule {
                    module: HardpointModule::BeamLaser,
                    mounting: HardpointMounting::Gimballed,
                    class: HardpointClass::Medium,
                    rating: ModuleRating::D,
                },
            ),
            (
                "$hpt_heatsinklauncher_turret_tiny_name;",
                ShipHardpointModule {
                    module: HardpointModule::HeatsinkLauncher,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::I,
                },
            ),
            (
                "Hpt_CausticSinkLauncher_Turret_Tiny",
                ShipHardpointModule {
                    module: HardpointModule::CausticSinkLauncher,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::I,
                },
            ),
            (
                "$hpt_chafflauncher_tiny_name;",
                ShipHardpointModule {
                    module: HardpointModule::ChaffLauncher,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::I,
                },
            ),
            (
                "$hpt_shieldbooster_size0_class5_name;",
                ShipHardpointModule {
                    module: HardpointModule::ShieldBooster,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::A,
                },
            ),
            (
                "Hpt_Guardian_GaussCannon_Fixed_Medium",
                ShipHardpointModule {
                    module: HardpointModule::GuardianGaussCannon,
                    mounting: HardpointMounting::Fixed,
                    class: HardpointClass::Medium,
                    rating: ModuleRating::B,
                },
            ),
            (
                "Hpt_CargoScanner_Size0_Class1",
                ShipHardpointModule {
                    module: HardpointModule::ManifestScanner,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::E,
                },
            ),
            (
                "Hpt_PlasmaAccelerator_Fixed_Large_Advanced",
                ShipHardpointModule {
                    module: HardpointModule::AdvancedPlasmaAccelerator,
                    mounting: HardpointMounting::Fixed,
                    class: HardpointClass::Large,
                    rating: ModuleRating::B,
                },
            ),
            (
                "Hpt_MkIIPlasmaShockAutocannon_Fixed_Large",
                ShipHardpointModule {
                    module: HardpointModule::MkIIPlasmaShockAccelerator,
                    mounting: HardpointMounting::Fixed,
                    class: HardpointClass::Large,
                    rating: ModuleRating::B,
                },
            ),
            (
                "Hpt_Railgun_Fixed_Medium",
                ShipHardpointModule {
                    module: HardpointModule::RailGun,
                    mounting: HardpointMounting::Fixed,
                    class: HardpointClass::Medium,
                    rating: ModuleRating::B,
                },
            ),
            (
                "Hpt_ManifestScanNeutraliser",
                ShipHardpointModule {
                    module: HardpointModule::ManifestScanNeutraliser,
                    mounting: HardpointMounting::Turreted,
                    class: HardpointClass::Tiny,
                    rating: ModuleRating::E,
                },
            ),
        ];

        for (case, expected) in test_cases {
            let result = ShipHardpointModule::from_str(case);

            dbg!(&result);
            assert!(result.is_ok());
            assert_eq!(result.unwrap(), expected);
        }
    }

    #[test]
    fn incorrect_combination_of_missing_mounting_type_and_size_is_rejected() {
        let result = ShipHardpointModule::from_str("$hpt_chafflauncher_mediun_name;");
        assert!(result.is_err());
    }
}
