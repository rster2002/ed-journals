use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArmorRating {
    LightweightAlloy,
    ReinforcedAlloy,
    MilitaryGradeComposite,
    MirroredSurfaceComposite,
    ReactiveSurfaceComposite,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    Unknown(u8),

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    UnknownString(String),
}

#[derive(Debug, Error)]
pub enum ArmorRatingError {
    #[error("Unknown armor rating: {0}")]
    UnknownArmorRating(u8),

    #[error("Unknown armor rating string: '{0}'")]
    UnknownArmorRatingString(String),
}

impl TryFrom<u8> for ArmorRating {
    type Error = ArmorRatingError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            1 => ArmorRating::LightweightAlloy,
            2 => ArmorRating::ReinforcedAlloy,
            3 => ArmorRating::MilitaryGradeComposite,
            4 => ArmorRating::MirroredSurfaceComposite,
            5 => ArmorRating::ReactiveSurfaceComposite,

            #[cfg(feature = "allow-unknown")]
            _ => ArmorRating::Unknown(value),

            #[cfg(not(feature = "allow-unknown"))]
            _ => return Err(ArmorRatingError::UnknownArmorRating(value)),
        })
    }
}

impl FromStr for ArmorRating {
    type Err = ArmorRatingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let string: &str = &s.to_ascii_lowercase();

        Ok(match string {
            "lightweight" => ArmorRating::LightweightAlloy,
            "reinforced" => ArmorRating::ReinforcedAlloy,
            "military" => ArmorRating::MilitaryGradeComposite,
            "mirrored" => ArmorRating::MirroredSurfaceComposite,
            "reactive" => ArmorRating::ReactiveSurfaceComposite,

            #[cfg(feature = "allow-unknown")]
            _ => ArmorRating::UnknownString(s.to_string()),

            #[cfg(not(feature = "allow-unknown"))]
            _ => return Err(ArmorRatingError::UnknownArmorRatingString(s.to_string())),
        })
    }
}

impl Display for ArmorRating {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ArmorRating::LightweightAlloy => "Lightweight Alloy",
                ArmorRating::ReinforcedAlloy => "Reinforced Alloy",
                ArmorRating::MilitaryGradeComposite => "Military Grade Composite",
                ArmorRating::MirroredSurfaceComposite => "Mirrored Surface Composite",
                ArmorRating::ReactiveSurfaceComposite => "Reactive Surface Composite",

                #[cfg(feature = "allow-unknown")]
                ArmorRating::Unknown(_) => "Unknown composite",

                #[cfg(feature = "allow-unknown")]
                ArmorRating::UnknownString(_) => "Unknown composite",
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::ship::ArmorRating;

    #[test]
    fn armor_is_ordered_where_hull_boost_is_greater() {
        assert!(ArmorRating::MilitaryGradeComposite > ArmorRating::ReinforcedAlloy);
        assert!(ArmorRating::ReinforcedAlloy > ArmorRating::LightweightAlloy);

        // Eq hull boost is then sorted by credit cost.
        assert!(ArmorRating::ReactiveSurfaceComposite > ArmorRating::MirroredSurfaceComposite);
        assert!(ArmorRating::MirroredSurfaceComposite > ArmorRating::MilitaryGradeComposite);
    }
}
