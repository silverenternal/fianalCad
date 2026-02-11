//! Core module for CAD entities and document management
//!
//! This module provides the fundamental building blocks of the CAD system:
//! - Geometric entities (points, lines, circles)
//! - Geometric calculations and transformations
//! - Document structures for organizing CAD data

pub mod entities;
pub mod extended_entity;
pub mod geometry;
pub mod document;
pub mod boundary_detection;
pub mod material_assignment;