use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InternalType {
    Core,
    Optional,
}

impl InternalType {
    pub fn is_core(&self) -> bool {
        matches!(self, InternalType::Core)
    }
    
    pub fn is_optional(&self) -> bool {
        matches!(self, InternalType::Optional)
    }
}
