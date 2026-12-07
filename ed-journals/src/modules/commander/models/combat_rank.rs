use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::deserialize_in_order_impl;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CombatRank {
    Harmless,
    MostlyHarmless,
    Novice,
    Competent,
    Expert,
    Master,
    Dangerous,
    Deadly,
    Elite,
    EliteI,
    EliteII,
    EliteIII,
    EliteIV,
    EliteV,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    UnknownU8(u8),

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    UnknownString(String),
}

#[derive(Debug, Error)]
pub enum CombatRankError {
    #[error("Unknown combat rank with id '{0}'")]
    UnknownCombatRank(u8),

    #[error("Unknown combat rank string: '{0}'")]
    UnknownCombatString(String),

    #[error("Incorrect type used for combat rank")]
    IncorrectType,
}

impl TryFrom<u8> for CombatRank {
    type Error = CombatRankError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(CombatRank::Harmless),
            1 => Ok(CombatRank::MostlyHarmless),
            2 => Ok(CombatRank::Novice),
            3 => Ok(CombatRank::Competent),
            4 => Ok(CombatRank::Expert),
            5 => Ok(CombatRank::Master),
            6 => Ok(CombatRank::Dangerous),
            7 => Ok(CombatRank::Deadly),
            8 => Ok(CombatRank::Elite),
            9 => Ok(CombatRank::EliteI),
            10 => Ok(CombatRank::EliteII),
            11 => Ok(CombatRank::EliteIII),
            12 => Ok(CombatRank::EliteIV),
            13 => Ok(CombatRank::EliteV),

            #[cfg(feature = "allow-unknown")]
            _ => Ok(CombatRank::UnknownU8(value)),

            #[cfg(not(feature = "allow-unknown"))]
            _ => Err(CombatRankError::UnknownCombatRank(value)),
        }
    }
}

impl FromStr for CombatRank {
    type Err = CombatRankError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Harmless" => Ok(CombatRank::Harmless),
            "MostlyHarmless" => Ok(CombatRank::MostlyHarmless),
            "Novice" => Ok(CombatRank::Novice),
            "Competent" => Ok(CombatRank::Competent),
            "Expert" => Ok(CombatRank::Expert),
            "Master" => Ok(CombatRank::Master),
            "Dangerous" => Ok(CombatRank::Dangerous),
            "Deadly" => Ok(CombatRank::Deadly),
            "Elite" => Ok(CombatRank::Elite),
            "EliteI" => Ok(CombatRank::EliteI),
            "EliteII" => Ok(CombatRank::EliteII),
            "EliteIII" => Ok(CombatRank::EliteIII),
            "EliteIV" => Ok(CombatRank::EliteIV),
            "EliteV" => Ok(CombatRank::EliteV),

            #[cfg(feature = "allow-unknown")]
            _ => Ok(CombatRank::UnknownString(s.to_string())),

            #[cfg(not(feature = "allow-unknown"))]
            _ => Err(CombatRankError::UnknownCombatString(s.to_string())),
        }
    }
}

deserialize_in_order_impl!(
    CombatRank =>
        A ? u8,
        B # String,
);

impl Display for CombatRank {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                CombatRank::Harmless => "Harmless",
                CombatRank::MostlyHarmless => "Mostly Harmless",
                CombatRank::Novice => "Novice",
                CombatRank::Competent => "Competent",
                CombatRank::Expert => "Expert",
                CombatRank::Master => "Master",
                CombatRank::Dangerous => "Dangerous",
                CombatRank::Deadly => "Deadly",
                CombatRank::Elite => "Elite",
                CombatRank::EliteI => "Elite I",
                CombatRank::EliteII => "Elite II",
                CombatRank::EliteIII => "Elite III",
                CombatRank::EliteIV => "Elite IV",
                CombatRank::EliteV => "Elite V",

                #[cfg(feature = "allow-unknown")]
                CombatRank::UnknownU8(unknown) =>
                    return write!(f, "Unknown combat rank nr: {unknown}"),

                #[cfg(feature = "allow-unknown")]
                CombatRank::UnknownString(unknown) =>
                    return write!(f, "Unknown combat rank: {unknown}"),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::commander::CombatRank;

    #[test]
    fn combat_rank_orders_where_elite_v_is_greatest() {
        assert!(CombatRank::Harmless < CombatRank::MostlyHarmless);
        assert!(CombatRank::MostlyHarmless < CombatRank::Novice);
        assert!(CombatRank::Novice < CombatRank::Competent);
        assert!(CombatRank::Competent < CombatRank::Expert);
        assert!(CombatRank::Expert < CombatRank::Master);
        assert!(CombatRank::Master < CombatRank::Dangerous);
        assert!(CombatRank::Dangerous < CombatRank::Deadly);
        assert!(CombatRank::Deadly < CombatRank::Elite);
        assert!(CombatRank::Elite < CombatRank::EliteI);
        assert!(CombatRank::EliteI < CombatRank::EliteII);
        assert!(CombatRank::EliteII < CombatRank::EliteIII);
        assert!(CombatRank::EliteIII < CombatRank::EliteIV);
        assert!(CombatRank::EliteIV < CombatRank::EliteV);
    }
}
