use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RingClass {
    #[serde(rename = "eRingClass_Rocky")]
    Rocky,

    #[serde(rename = "eRingClass_Metalic")]
    Metallic,

    #[serde(rename = "eRingClass_MetalRich")]
    MetalRich,

    #[serde(rename = "eRingClass_Icy")]
    Icy,
}
