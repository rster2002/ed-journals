use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TerraformState {
    #[serde(alias = "")]
    None,
    Terraformable,
    Terraforming,
    Terraformed,
}
