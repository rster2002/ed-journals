use serde::Serialize;

/// Helper struct that contains the very minimum displayable information for a system.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq, Hash)]
pub struct PartialSystemInfo {
    pub system_address: u64,
    pub star_name: String,
}
