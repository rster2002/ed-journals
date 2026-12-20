use std::fmt::{Display, Formatter};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The state a faction can be in. The primary faction for a system also dictates the state of the
/// system as a whole.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FactionState {
    Blight,
    Boom,
    Bust,
    CivilLiberty,
    CivilUnrest,
    CivilWar,
    ColdWar,
    Colonisation,
    Drought,
    Election,
    Exiled,
    Expansion,
    Famine,
    HistoricEvent,
    InfrastructureFailure,
    Investment,
    Lockdown,
    NaturalDisaster,
    Outbreak,
    PirateAttack,
    PublicHoliday,
    Retreat,
    Revolution,
    TechnologicalLeap,
    Terrorism,
    TradeWar,
    War,
    None,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}

impl FromStr for FactionState {
    type Err = serde_json::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(serde_json::from_value(Value::String(s.to_string()))?)
    }
}

impl Display for FactionState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FactionState::Blight => "Blight",
                FactionState::Boom => "Boom",
                FactionState::Bust => "Bust",
                FactionState::CivilLiberty => "Civil Liberty",
                FactionState::CivilUnrest => "Civil Unrest",
                FactionState::CivilWar => "Civil War",
                FactionState::ColdWar => "Cold War",
                FactionState::Colonisation => "Colonisation",
                FactionState::Drought => "Drought",
                FactionState::Election => "Election",
                FactionState::Exiled => "Exiled",
                FactionState::Expansion => "Expansion",
                FactionState::Famine => "Famine",
                FactionState::HistoricEvent => "Historic Event",
                FactionState::InfrastructureFailure => "Infrastructure Failure",
                FactionState::Investment => "Investment",
                FactionState::Lockdown => "Lockdown",
                FactionState::NaturalDisaster => "Natural Disaster",
                FactionState::Outbreak => "Outbreak",
                FactionState::PirateAttack => "Pirate Attack",
                FactionState::PublicHoliday => "Public Holiday",
                FactionState::Retreat => "Retreat",
                FactionState::Revolution => "Revolution",
                FactionState::TechnologicalLeap => "Technological Leap",
                FactionState::Terrorism => "Terrorism",
                FactionState::TradeWar => "Trade War",
                FactionState::War => "War",
                FactionState::None => "None",

                #[cfg(feature = "allow-unknown")]
                FactionState::Unknown(unknown) =>
                    return write!(f, "Unknown faction state: {unknown}"),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use crate::civilization::FactionState;

    #[test]
    fn edcd_faction_states_are_parsed_correctly() {
        let content = include_str!("../../../../../test-files/FDevIDs/factionstate.csv");
        let mut lines = content.lines();

        lines.next();

        for line in lines {
            let mut parts = line.split(',');
            let input = parts.next().unwrap();

            let result = FactionState::from_str(input);

            assert!(dbg!(result).is_ok());
        }
    }
}
