use std::fmt::{Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HardpointMounting {
    #[serde(rename = "Turret", alias = "turret", alias = "Turreted")]
    Turreted,

    #[serde(rename = "Gimbal", alias = "gimbal", alias = "Gimballed")]
    Gimballed,

    #[serde(rename = "Fixed", alias = "fixed")]
    Fixed,
}

impl FromStr for HardpointMounting {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        serde_json::from_value(Value::String(s.to_string()))
    }
}

impl Display for HardpointMounting {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                HardpointMounting::Fixed => "Fixed",
                HardpointMounting::Gimballed => "Gimballed",
                HardpointMounting::Turreted => "Turreted",
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::ship::HardpointMounting;

    #[test]
    fn hardpoint_mounting_sorts_where_stronger_is_greater() {
        assert!(HardpointMounting::Fixed > HardpointMounting::Gimballed);
        assert!(HardpointMounting::Gimballed > HardpointMounting::Turreted);
    }
}
