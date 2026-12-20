use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::Serialize;
use thiserror::Error;

use crate::from_str_deserialize_impl;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(not(feature = "allow-unknown"), non_exhaustive)]
pub enum ShipType {
    Adder,
    AllianceChallenger,
    AllianceChieftain,
    AllianceCrusader,
    Anaconda,
    AnacondaMkII,
    AspExplorer,
    AspScout,
    BelugaLiner,
    CaspianExplorer,
    CobraMkIII,
    CobraMkIV,
    CobraMkV,
    Copperhead,
    Corsair,
    DiamondBackExplorer,
    DiamondBackScout,
    Dolphin,
    Eagle,
    FederalAssaultShip,
    FederalCorvette,
    FederalDropship,
    FederalGunship,
    FerDeLance,
    Hauler,
    ImperialClipper,
    ImperialCourier,
    ImperialCutter,
    ImperialEagle,
    Keelback,
    KestrelMkII,
    KraitMkII,
    KraitPhantom,
    LynxHighliner,
    Mamba,
    Mandalay,
    Orca,
    PantherClipperMkII,
    Python,
    PythonMkII,
    SideWinder,
    Type10Defender,
    Type6Transporter,
    Type7Transporter,
    Type8Transporter,
    Type9Heavy,
    Type11Prospector,
    ViperMkIII,
    ViperMkIV,
    Vulture,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    Unknown(String),
}

#[derive(Debug, Error)]
pub enum ShipTypeError {
    #[error("Unknown ship type: '{0}'")]
    UnknownShipType(String),
}

impl FromStr for ShipType {
    type Err = ShipTypeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let string: &str = &s.to_ascii_lowercase();

        Ok(match string {
            "adder" => ShipType::Adder,
            "anaconda" => ShipType::Anaconda,
            "anacondamkii" => ShipType::AnacondaMkII,
            "asp" => ShipType::AspExplorer,
            "asp_scout" => ShipType::AspScout,
            "belugaliner" => ShipType::BelugaLiner,
            "cobramkiii" => ShipType::CobraMkIII,
            "cobramkiv" => ShipType::CobraMkIV,
            "cobramkv" => ShipType::CobraMkV,
            "mediumsmuggler01" => ShipType::Copperhead,
            "corsair" => ShipType::Corsair,
            "cutter" => ShipType::ImperialCutter,
            "diamondback" => ShipType::DiamondBackScout,
            "diamondbackxl" => ShipType::DiamondBackExplorer,
            "dolphin" => ShipType::Dolphin,
            "eagle" => ShipType::Eagle,
            "empire_courier" => ShipType::ImperialCourier,
            "empire_eagle" => ShipType::ImperialEagle,
            "empire_trader" => ShipType::ImperialClipper,
            "explorer_nx" => ShipType::CaspianExplorer,
            "federation_corvette" => ShipType::FederalCorvette,
            "federation_dropship" => ShipType::FederalDropship,
            "federation_dropship_mkii" => ShipType::FederalAssaultShip,
            "federation_gunship" => ShipType::FederalGunship,
            "ferdelance" => ShipType::FerDeLance,
            "hauler" => ShipType::Hauler,
            "independant_trader" => ShipType::Keelback,
            "krait_light" => ShipType::KraitPhantom,
            "krait_mkii" => ShipType::KraitMkII,
            "mediumtransport01" => ShipType::LynxHighliner,
            "lakonminer" => ShipType::Type11Prospector,
            "mamba" => ShipType::Mamba,
            "mandalay" => ShipType::Mandalay,
            "orca" => ShipType::Orca,
            "panthermkii" => ShipType::PantherClipperMkII,
            "python" => ShipType::Python,
            "python_nx" => ShipType::PythonMkII,
            "sidewinder" => ShipType::SideWinder,
            "smallcombat01_nx" => ShipType::KestrelMkII,
            "type6" => ShipType::Type6Transporter,
            "type7" => ShipType::Type7Transporter,
            "type8" => ShipType::Type8Transporter,
            "type9" => ShipType::Type9Heavy,
            "type9_military" => ShipType::Type10Defender,
            "typex" => ShipType::AllianceChieftain,
            "typex_2" => ShipType::AllianceCrusader,
            "typex_3" => ShipType::AllianceChallenger,
            "viper" => ShipType::ViperMkIII,
            "viper_mkiv" => ShipType::ViperMkIV,
            "vulture" => ShipType::Vulture,

            #[cfg(feature = "allow-unknown")]
            _ => ShipType::Unknown(s.to_string()),

            #[cfg(not(feature = "allow-unknown"))]
            _ => return Err(ShipTypeError::UnknownShipType(s.to_string())),
        })
    }
}

from_str_deserialize_impl!(ShipType);

impl Display for ShipType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ShipType::Adder => "Adder",
                ShipType::AllianceChallenger => "Alliance Challenger",
                ShipType::AllianceChieftain => "Alliance Chieftain",
                ShipType::AllianceCrusader => "Alliance Crusader",
                ShipType::Anaconda => "Anaconda",
                ShipType::AnacondaMkII => "Anaconda Mk II",
                ShipType::AspExplorer => "Asp Explorer",
                ShipType::AspScout => "Asp Scout",
                ShipType::BelugaLiner => "Beluga Liner",
                ShipType::CaspianExplorer => "Caspian Explorer",
                ShipType::CobraMkIII => "Cobra Mk III",
                ShipType::CobraMkIV => "Cobra Mk IV",
                ShipType::CobraMkV => "Cobra Mk V",
                ShipType::Copperhead => "Copperhead",
                ShipType::Corsair => "Corsair",
                ShipType::DiamondBackExplorer => "Diamondback Explorer",
                ShipType::DiamondBackScout => "Diamondback Scout",
                ShipType::Dolphin => "Dolphin",
                ShipType::Eagle => "Eagle",
                ShipType::FederalAssaultShip => "Federal Assault Ship",
                ShipType::FederalCorvette => "Federal Corvette",
                ShipType::FederalDropship => "Federal Dropship",
                ShipType::FederalGunship => "Federal Gunship",
                ShipType::FerDeLance => "Fer-de-Lance",
                ShipType::Hauler => "Hauler",
                ShipType::ImperialClipper => "Imperial Clipper",
                ShipType::ImperialCourier => "Imperial Courier",
                ShipType::ImperialCutter => "Imperial Cutter",
                ShipType::ImperialEagle => "Imperial Eagle",
                ShipType::Keelback => "Keelback",
                ShipType::KestrelMkII => "Kestrel Mk II",
                ShipType::KraitMkII => "Krait Mk II",
                ShipType::KraitPhantom => "Krait Phantom",
                ShipType::LynxHighliner => "Lynx Highliner",
                ShipType::Mamba => "Mamba",
                ShipType::Mandalay => "Mandalay",
                ShipType::Orca => "Orca",
                ShipType::PantherClipperMkII => "Panther Clipper MkII",
                ShipType::Python => "Python",
                ShipType::PythonMkII => "Python Mk II",
                ShipType::SideWinder => "Sidewinder",
                ShipType::Type6Transporter => "Type-6 Transporter",
                ShipType::Type7Transporter => "Type-7 Transporter",
                ShipType::Type8Transporter => "Type-8 Transporter",
                ShipType::Type9Heavy => "Type-9 Heavy",
                ShipType::Type10Defender => "Type-10 Defender",
                ShipType::Type11Prospector => "Type-11 Prospector",
                ShipType::ViperMkIII => "Viper Mk III",
                ShipType::ViperMkIV => "Viper Mk IV",
                ShipType::Vulture => "Vulture",

                #[cfg(feature = "allow-unknown")]
                ShipType::Unknown(unknown) => unknown,
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::ship::ShipType;

    #[test]
    fn edcd_ship_types_parse_correctly() {
        let content = include_str!("../../../../../test-files/FDevIDs/shipyard.csv");
        let mut lines = content.lines();

        lines.next();

        for line in lines {
            let mut parts = line.split(',');
            let _id = parts.next().unwrap();
            let input = parts.next().unwrap();

            let parsed = input.parse::<ShipType>();

            dbg!(&input);
            dbg!(&parsed);
            assert!(parsed.is_ok());
        }
    }
}
