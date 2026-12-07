use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HardpointType {
    FullSized,
    Utility,
}
