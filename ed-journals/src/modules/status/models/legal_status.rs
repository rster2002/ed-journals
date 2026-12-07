use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LegalStatus {
    Allied,
    Clean,
    None,
    Unknown,
    Lawless,
    Enemy,
    WantedEnemy,
    Hunter,
    IllegalCargo,
    Speeding,
    Wanted,
    Hostile,
    PassengerWanted,
    Warrant,
    Thargoid,
}
