//! Elite Dangerous create journal log files which contain information about various events that
//! happen in the game. This module provides models and readers for working with these files.
//!
//! * The [LogEvent](logs::LogEvent) struct is a single entry in a log file and is what is emitted by the different
//!   kinds of readers.
//! * The [LogEventContent](logs::LogEventContent) is the actual content of the entry and is a large enum containing all
//!   the different types of events that are logged.
//!
//! Using these models, you can read the contents of the journal log files. Note however that this
//! is **lossy**, meaning that it is possible to deserialize the contents of a log file, but it is
//! not possible to serialize the resulting entry back to the same log entry. It is possible to
//! serialize the contents using [serde], but this will have a different shape than how it was
//! originally formatted on the log file.

pub use content::log_event_content::*;
pub use content::LogEvent;
pub use content::LogEventContent;
pub use content::LogEventContentKind;

/// Contains models for all the different events that are written in the log files.
mod content;
