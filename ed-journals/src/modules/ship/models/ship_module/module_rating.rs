use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::Serialize;
use thiserror::Error;

use crate::modules::ship::{ArmorRating, ArmorModule};

/// The class of a module. Not all classes are available for every module.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ModuleRating {
    I,
    H,
    G,
    F,
    E,
    D,
    C,
    B,
    A,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    Unknown,
}

#[derive(Debug, Error)]
pub enum ModuleRatingError {
    #[error("Unknown module class: {0}")]
    UnknownModuleRating(u8),

    #[error("Unknown module class string: '{0}'")]
    UnknownModuleRatingString(String),
}

impl TryFrom<u8> for ModuleRating {
    type Error = ModuleRatingError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            5 => Ok(ModuleRating::A),
            4 => Ok(ModuleRating::B),
            3 => Ok(ModuleRating::C),
            2 => Ok(ModuleRating::D),
            1 => Ok(ModuleRating::E),

            #[cfg(feature = "allow-unknown")]
            _ => Ok(ModuleRating::Unknown),

            #[cfg(not(feature = "allow-unknown"))]
            _ => Err(ModuleRatingError::UnknownModuleRating(value)),
        }
    }
}

impl FromStr for ModuleRating {
    type Err = ModuleRatingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A" | "a" => Ok(ModuleRating::A),
            "B" | "b" => Ok(ModuleRating::B),
            "C" | "c" => Ok(ModuleRating::C),
            "D" | "d" => Ok(ModuleRating::D),
            "E" | "e" => Ok(ModuleRating::E),
            "F" | "f" => Ok(ModuleRating::F),
            "G" | "g" => Ok(ModuleRating::G),
            "H" | "h" => Ok(ModuleRating::H),
            "I" | "i" => Ok(ModuleRating::I),

            #[cfg(feature = "allow-unknown")]
            _ => Ok(ModuleRating::Unknown),

            #[cfg(not(feature = "allow-unknown"))]
            _ => Err(ModuleRatingError::UnknownModuleRatingString(s.to_string())),
        }
    }
}

impl Display for ModuleRating {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ModuleRating::A => "A",
                ModuleRating::B => "B",
                ModuleRating::C => "C",
                ModuleRating::D => "D",
                ModuleRating::E => "E",
                ModuleRating::F => "F",
                ModuleRating::G => "G",
                ModuleRating::H => "H",
                ModuleRating::I => "I",

                #[cfg(feature = "allow-unknown")]
                ModuleRating::Unknown => "U",
            }
        )
    }
}

impl From<&ArmorRating> for ModuleRating {
    fn from(value: &ArmorRating) -> Self {
        match value {
            ArmorRating::LightweightAlloy => ModuleRating::C,
            ArmorRating::ReinforcedAlloy => ModuleRating::B,
            ArmorRating::MilitaryGradeComposite => ModuleRating::A,
            ArmorRating::MirroredSurfaceComposite => ModuleRating::A,
            ArmorRating::ReactiveSurfaceComposite => ModuleRating::A,

            #[cfg(feature = "allow-unknown")]
            ArmorRating::Unknown(_) => ModuleRating::Unknown,

            #[cfg(feature = "allow-unknown")]
            ArmorRating::UnknownString(_) => ModuleRating::Unknown,
        }
    }
}

impl From<ArmorRating> for ModuleRating {
    fn from(value: ArmorRating) -> Self {
        (&value).into()
    }
}

impl From<&ArmorModule> for ModuleRating {
    fn from(value: &ArmorModule) -> Self {
        (&value.rating).into()
    }
}

impl From<ArmorModule> for ModuleRating {
    fn from(value: ArmorModule) -> Self {
        value.rating.into()
    }
}

#[cfg(test)]
mod tests {
    use crate::ship::ModuleRating;

    #[test]
    fn module_class_sorts_where_better_is_greater() {
        assert!(ModuleRating::A > ModuleRating::B);
        assert!(ModuleRating::B > ModuleRating::C);
        assert!(ModuleRating::C > ModuleRating::D);
        assert!(ModuleRating::D > ModuleRating::E);
        assert!(ModuleRating::E > ModuleRating::F);
        assert!(ModuleRating::F > ModuleRating::G);
        assert!(ModuleRating::G > ModuleRating::H);
        assert!(ModuleRating::H > ModuleRating::I);
    }
}
