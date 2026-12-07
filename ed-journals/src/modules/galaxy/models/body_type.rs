use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BodyType {
    AsteroidCluster,
    PlanetaryRing,
    Station,
    Star,
    StellarRing,
    Planet,

    // TODO add description on when this is used
    Null,

    #[cfg(feature = "allow-unknown")]
    #[cfg_attr(docsrs, doc(cfg(feature = "allow-unknown")))]
    Unknown(String),
}
