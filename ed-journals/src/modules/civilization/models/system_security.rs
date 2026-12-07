use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

/// The level of security present in a system which controls how much security force is present in
/// the system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SystemSecurity {
    #[serde(rename = "$GALAXY_MAP_INFO_state_lawless;")]
    Lawless,

    #[serde(rename = "$GAlAXY_MAP_INFO_state_anarchy;")]
    Anarchy,

    #[serde(rename = "$SYSTEM_SECURITY_low;")]
    Low,

    #[serde(rename = "$SYSTEM_SECURITY_medium;")]
    Medium,

    #[serde(rename = "$SYSTEM_SECURITY_high;")]
    High,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    #[serde(untagged)]
    Unknown(String),
}

impl Display for SystemSecurity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                SystemSecurity::High => "High",
                SystemSecurity::Medium => "Medium",
                SystemSecurity::Low => "Low",
                SystemSecurity::Anarchy => "Anarchy",
                SystemSecurity::Lawless => "Lawless",

                #[cfg(feature = "allow-unknown")]
                SystemSecurity::Unknown(unknown) =>
                    return write!(f, "Unknown system security: {unknown}"),
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::civilization::SystemSecurity;

    #[test]
    fn system_security_orders_where_high_security_is_greater() {
        assert!(SystemSecurity::High > SystemSecurity::Medium);
        assert!(SystemSecurity::Medium > SystemSecurity::Low);
        assert!(SystemSecurity::Low > SystemSecurity::Anarchy);
        assert!(SystemSecurity::Anarchy > SystemSecurity::Lawless);
    }
}
