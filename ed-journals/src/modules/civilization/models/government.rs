use std::fmt::{Display, Formatter};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The type of government.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Government {
    #[serde(alias = "$government_Anarchy;")]
    Anarchy,

    #[serde(alias = "$government_Communism;")]
    Communism,

    #[serde(alias = "$government_Confederacy;")]
    Confederacy,

    #[serde(alias = "$government_Cooperative;")]
    Cooperative,

    #[serde(alias = "$government_Corporate;")]
    Corporate,

    #[serde(alias = "$government_Democracy;")]
    Democracy,

    #[serde(alias = "$government_Dictatorship;")]
    Dictatorship,

    #[serde(alias = "$government_Feudal;")]
    Feudal,

    #[serde(alias = "$government_Patronage;")]
    Patronage,

    #[serde(alias = "$government_PrisonColony;")]
    PrisonColony,

    #[serde(alias = "$government_Theocracy;")]
    Theocracy,

    #[serde(alias = "$government_Engineer;")]
    Engineer,

    #[serde(alias = "$government_Prison;")]
    Prison,

    #[serde(alias = "$government_Megaconstruction;")]
    Megastructure,

    #[serde(alias = "$government_Imperial;")]
    Imperial,

    /// Private ownership indicates a fleet carrier that is owned by a player.
    #[serde(alias = "$government_Carrier;")]
    PrivateOwnership,

    #[serde(alias = "$government_None;")]
    None,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}

impl FromStr for Government {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(serde_json::from_value(Value::String(s.to_string()))?)
    }
}

impl Display for Government {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Government::Anarchy => "Anarchy",
                Government::Communism => "Communism",
                Government::Confederacy => "Confederacy",
                Government::Cooperative => "Cooperative",
                Government::Corporate => "Corporate",
                Government::Democracy => "Democracy",
                Government::Dictatorship => "Dictatorship",
                Government::Engineer => "Engineer",
                Government::Feudal => "Feudal",
                Government::Patronage => "Patronage",
                Government::Prison => "Prison",
                Government::PrisonColony => "Prison Colony",
                Government::PrivateOwnership => "Private Ownership",
                Government::Theocracy => "Theocracy",
                Government::Megastructure => "Megastructure",
                Government::Imperial => "Imperial",

                Government::None => "None",

                #[cfg(feature = "allow-unknown")]
                Government::Unknown(unknown) => return write!(f, "Unknown government: {unknown}"),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::civilization::Government;

    #[test]
    fn edcd_governments_parse_correctly() {
        let content = include_str!("../../../../../test-files/FDevIDs/government.csv");
        let mut lines = content.lines();

        lines.next();

        for line in lines {
            let mut parts = line.split(',');
            let input = parts.next().unwrap();

            let parsed = input.parse::<Government>();

            dbg!(&input);
            dbg!(&parsed);
            assert!(parsed.is_ok());
        }
    }
}
