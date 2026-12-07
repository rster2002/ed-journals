//! Fired whenever the player cracks open an asteroid.

use serde::{Deserialize, Serialize};

/// Fired whenever the player cracks open an asteroid.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "PascalCase")]
pub struct AsteroidCrackedEvent {
    /// The body of the ring where the player cracked the asteroid.
    pub body: String,
}
