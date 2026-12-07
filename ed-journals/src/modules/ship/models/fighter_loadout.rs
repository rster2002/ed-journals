use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FighterLoadout {
    #[serde(rename = "zero")]
    Zero,

    #[serde(rename = "one")]
    One,

    #[serde(rename = "two")]
    Two,

    #[serde(rename = "three")]
    Three,

    #[serde(rename = "four")]
    Four,

    #[serde(rename = "default")]
    Default,

    #[serde(rename = "starter")]
    Starter,

    #[serde(rename = "at")]
    At,
}
