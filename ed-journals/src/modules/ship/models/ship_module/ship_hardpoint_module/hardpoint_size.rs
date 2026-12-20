use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::Serialize;
use thiserror::Error;

/// The class (size) that hardpoints can have. [HardpointClass::Tiny] is used for utility mounts,
/// and the other classes are used for full-sized modules.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HardpointClass {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
}

impl HardpointClass {
    /// Returns the number for the given class. This is, for example, used to display the size for
    /// modules.
    pub fn size_nr(&self) -> u8 {
        match self {
            HardpointClass::Tiny => 0,
            HardpointClass::Small => 1,
            HardpointClass::Medium => 2,
            HardpointClass::Large => 3,
            HardpointClass::Huge => 4,
        }
    }

    /// Returns the character used to display the size for ship slots.
    pub fn size_char(&self) -> char {
        match self {
            HardpointClass::Tiny => 'T',
            HardpointClass::Small => 'S',
            HardpointClass::Medium => 'M',
            HardpointClass::Large => 'L',
            HardpointClass::Huge => 'H',
        }
    }

    /// Whether the hardpoint is a utility slot.
    pub fn is_utility(&self) -> bool {
        matches!(self, HardpointClass::Tiny)
    }
}

#[derive(Debug, Error)]
pub enum HardpointSizeError {
    #[error("Unknown hardpoint size number: {0}")]
    UnknownHardpointSizeNumber(u8),

    #[error("Unknown hardpoint size: {0}")]
    UnknownHardpointSize(String),
}

impl FromStr for HardpointClass {
    type Err = HardpointSizeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "Tiny" => HardpointClass::Tiny,
            "tiny" => HardpointClass::Tiny,
            "Small" => HardpointClass::Small,
            "small" => HardpointClass::Small,
            "Medium" => HardpointClass::Medium,
            "medium" => HardpointClass::Medium,
            "Large" => HardpointClass::Large,
            "large" => HardpointClass::Large,
            "Huge" => HardpointClass::Huge,
            "huge" => HardpointClass::Huge,
            _ => return Err(HardpointSizeError::UnknownHardpointSize(s.to_string())),
        })
    }
}

impl From<HardpointClass> for u8 {
    fn from(val: HardpointClass) -> Self {
        val.size_nr()
    }
}

impl From<HardpointClass> for char {
    fn from(val: HardpointClass) -> Self {
        val.size_char()
    }
}

impl TryFrom<u8> for HardpointClass {
    type Error = HardpointSizeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => HardpointClass::Tiny,
            1 => HardpointClass::Small,
            2 => HardpointClass::Medium,
            3 => HardpointClass::Large,
            4 => HardpointClass::Huge,
            _ => return Err(HardpointSizeError::UnknownHardpointSizeNumber(value)),
        })
    }
}

impl Display for HardpointClass {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                HardpointClass::Tiny => "Tiny",
                HardpointClass::Small => "Small",
                HardpointClass::Medium => "Medium",
                HardpointClass::Large => "Large",
                HardpointClass::Huge => "Huge",
            }
        )
    }
}
