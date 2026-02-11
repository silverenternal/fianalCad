//! Utility modules for the CAD application
//!
//! Contains error types, mathematical utilities, logging, etc.

pub mod error;
pub mod math;
pub mod logger;
pub mod path_utils;

pub use error::{CadError, CadResult};
pub use math::*;
pub use logger::init_logger;
pub use path_utils::*;