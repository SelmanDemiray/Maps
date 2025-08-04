//! Core data types and models for Kingston street visualization

pub mod error;
pub mod models;
pub mod storage;

pub use error::{Error, Result};
pub use models::*;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::error::{Error, Result};
    pub use crate::models::{Road, HighwayType, RoadAttributes, Coordinate, BoundingBox};
    pub use crate::storage::{DataStore, QueryFilter};
}
