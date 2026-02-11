//! DXF writer implementation
//!
//! Serializes CAD documents to DXF (Drawing Exchange Format) files

use std::fs::File;
use std::io::Write;
use crate::core::document::Document;
use crate::core::entities::{Entity, Point, Line, Circle};
use crate::utils::error::CadError;

pub struct DxfWriter;

impl DxfWriter {
    pub fn new() -> Self {
        DxfWriter
    }

    /// Write a Document to a DXF file
    pub fn write_to_file(&self, document: &Document, file_path: &str) -> Result<(), CadError> {
        let content = self.document_to_dxf_string(document)?;
        let mut file = File::create(file_path)?;
        file.write_all(content.as_bytes())?;
        Ok(())
    }

    /// Convert a Document to DXF string format
    pub fn document_to_dxf_string(&self, document: &Document) -> Result<String, CadError> {
        let mut dxf_content = String::new();

        // DXF header section
        dxf_content.push_str("0\nSECTION\n2\nHEADER\n");
        dxf_content.push_str("9\n$ACADVER\n1\nAC1015\n"); // AutoCAD R2000
        dxf_content.push_str("9\n$INSBASE\n10\n0.0\n20\n0.0\n30\n0.0\n"); // Insertion base point
        dxf_content.push_str("9\n$EXTMIN\n10\n0.0\n20\n0.0\n30\n0.0\n"); // Min extents
        dxf_content.push_str("9\n$EXTMAX\n10\n1000.0\n20\n1000.0\n30\n0.0\n"); // Max extents
        dxf_content.push_str("0\nENDSEC\n");

        // Tables section
        dxf_content.push_str("0\nSECTION\n2\nTABLES\n");

        // Layer table
        dxf_content.push_str("0\nTABLE\n2\nLAYER\n70\n");
        dxf_content.push_str(&format!("{}\n", document.get_layer_names().len())); // Number of layers

        for layer_name in document.get_layer_names() {
            dxf_content.push_str("0\nLAYER\n");
            dxf_content.push_str(&format!("2\n{}\n", layer_name)); // Layer name
            dxf_content.push_str("70\n0\n"); // Layer is not frozen
            dxf_content.push_str("62\n7\n"); // Color (white)
            dxf_content.push_str("6\nCONTINUOUS\n"); // Linetype
        }

        dxf_content.push_str("0\nENDTAB\n");
        dxf_content.push_str("0\nENDSEC\n");

        // Blocks section
        dxf_content.push_str("0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n");

        // Entities section
        dxf_content.push_str("0\nSECTION\n2\nENTITIES\n");

        // Add entities from all layers
        for (layer_name, entities) in document.get_all_entities() {
            for (_, entity) in entities {
                // Match the entity type and serialize appropriately
                if let Some(point) = entity.as_any().downcast_ref::<Point>() {
                    dxf_content.push_str(&self.point_to_dxf(point, layer_name)?);
                } else if let Some(line) = entity.as_any().downcast_ref::<Line>() {
                    dxf_content.push_str(&self.line_to_dxf(line, layer_name)?);
                } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
                    dxf_content.push_str(&self.circle_to_dxf(circle, layer_name)?);
                }
                // Add more entity types as needed
            }
        }

        dxf_content.push_str("0\nENDSEC\n");

        // Objects section (optional)
        dxf_content.push_str("0\nSECTION\n2\nOBJECTS\n0\nENDSEC\n");

        // File end
        dxf_content.push_str("0\nEOF\n");

        Ok(dxf_content)
    }

    /// Convert a Point entity to DXF format
    fn point_to_dxf(&self, point: &Point, layer_name: &str) -> Result<String, CadError> {
        let mut dxf_entity = String::new();
        dxf_entity.push_str("0\nPOINT\n");
        dxf_entity.push_str(&format!("8\n{}\n", layer_name)); // Layer
        dxf_entity.push_str(&format!("10\n{}\n", point.position().x)); // X coordinate
        dxf_entity.push_str(&format!("20\n{}\n", point.position().y)); // Y coordinate
        dxf_entity.push_str("30\n0.0\n"); // Z coordinate
        Ok(dxf_entity)
    }

    /// Convert a Line entity to DXF format
    fn line_to_dxf(&self, line: &Line, layer_name: &str) -> Result<String, CadError> {
        let mut dxf_entity = String::new();
        dxf_entity.push_str("0\nLINE\n");
        dxf_entity.push_str(&format!("8\n{}\n", layer_name)); // Layer
        dxf_entity.push_str(&format!("10\n{}\n", line.start().x)); // Start X
        dxf_entity.push_str(&format!("20\n{}\n", line.start().y)); // Start Y
        dxf_entity.push_str("30\n0.0\n"); // Start Z
        dxf_entity.push_str(&format!("11\n{}\n", line.end().x)); // End X
        dxf_entity.push_str(&format!("21\n{}\n", line.end().y)); // End Y
        dxf_entity.push_str("31\n0.0\n"); // End Z
        Ok(dxf_entity)
    }

    /// Convert a Circle entity to DXF format
    fn circle_to_dxf(&self, circle: &Circle, layer_name: &str) -> Result<String, CadError> {
        let mut dxf_entity = String::new();
        dxf_entity.push_str("0\nCIRCLE\n");
        dxf_entity.push_str(&format!("8\n{}\n", layer_name)); // Layer
        dxf_entity.push_str(&format!("10\n{}\n", circle.center().x)); // Center X
        dxf_entity.push_str(&format!("20\n{}\n", circle.center().y)); // Center Y
        dxf_entity.push_str("30\n0.0\n"); // Center Z
        dxf_entity.push_str(&format!("40\n{}\n", circle.radius())); // Radius
        Ok(dxf_entity)
    }
}