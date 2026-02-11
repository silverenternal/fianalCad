//! Document management core module
//!
//! Handles CAD documents, layers, and collections of entities

use std::collections::HashMap;
use glam::DVec2;
use crate::core::entities::Entity;
use crate::utils::{CadError, CadResult};

/// Layer structure
#[derive(Debug, Clone)]
pub struct Layer {
    name: String,
    visible: bool,
    locked: bool,
    entities: HashMap<String, Box<dyn Entity>>, // Map entities by ID
}

impl Layer {
    /// Create a new layer
    pub fn new(name: &str) -> Self {
        Layer {
            name: name.to_string(),
            visible: true,
            locked: false,
            entities: HashMap::new(),
        }
    }

    /// Get layer name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Set layer visibility
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Check if layer is visible
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Add an entity to the layer
    pub fn add_entity(&mut self, entity: Box<dyn Entity>) -> CadResult<()> {
        let id = entity.id().to_string();
        if self.entities.contains_key(&id) {
            return Err(CadError::EntityIdDuplicate(id));
        }
        if self.locked {
            return Err(CadError::UnsupportedOperation(format!(
                "Layer '{}' is locked, cannot add entities",
                self.name
            )));
        }
        self.entities.insert(id, entity);
        Ok(())
    }

    /// Get all entities in the layer
    pub fn entities(&self) -> &HashMap<String, Box<dyn Entity>> {
        &self.entities
    }

    /// Remove an entity by ID
    pub fn remove_entity(&mut self, id: &str) -> CadResult<()> {
        if self.locked {
            return Err(CadError::UnsupportedOperation(format!(
                "Layer '{}' is locked, cannot remove entities",
                self.name
            )));
        }
        if self.entities.remove(id).is_none() {
            return Err(CadError::ParseError(format!("Entity ID '{}' does not exist", id)));
        }
        Ok(())
    }
}

/// CAD document core structure
#[derive(Debug, Clone)]
pub struct Document {
    layers: HashMap<String, Layer>,
    active_layer: String,
    pub units: String, // Units (mm, cm, m, inch, etc.)
    pub precision: u8, // Decimal precision
}

impl Default for Document {
    fn default() -> Self {
        let mut layers = HashMap::new();
        // Create default 0 layer
        layers.insert("0".to_string(), Layer::new("0"));

        Document {
            layers,
            active_layer: "0".to_string(),
            units: "mm".to_string(),
            precision: 3,
        }
    }
}

impl Document {
    /// Create a new document
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a new layer
    pub fn create_layer(&mut self, name: &str) -> CadResult<()> {
        if self.layers.contains_key(name) {
            return Err(CadError::ParseError(format!("Layer '{}' already exists", name)));
        }
        self.layers.insert(name.to_string(), Layer::new(name));
        Ok(())
    }

    /// Switch to active layer
    pub fn set_active_layer(&mut self, name: &str) -> CadResult<()> {
        if !self.layers.contains_key(name) {
            return Err(CadError::LayerNotFound(name.to_string()));
        }
        self.active_layer = name.to_string();
        Ok(())
    }

    /// Add an entity to the current active layer
    pub fn add_entity(&mut self, entity: Box<dyn Entity>) -> CadResult<()> {
        let layer = self.layers.get_mut(&self.active_layer)
            .ok_or(CadError::LayerNotFound(self.active_layer.clone()))?;
        layer.add_entity(entity)
    }

    /// Get all layers
    pub fn layers(&self) -> &HashMap<String, Layer> {
        &self.layers
    }

    /// Find an entity by ID (across layers)
    pub fn find_entity(&self, id: &str) -> Option<&Box<dyn Entity>> {
        for layer in self.layers.values() {
            if let Some(entity) = layer.entities().get(id) {
                return Some(entity);
            }
        }
        None
    }

    /// Get all layer names
    pub fn get_layer_names(&self) -> Vec<String> {
        self.layers.keys().cloned().collect()
    }

    /// Get all entities in all visible layers
    pub fn get_all_entities(&self) -> Vec<(&String, &HashMap<String, Box<dyn Entity>>)> {
        self.layers.iter()
            .filter(|(_, layer)| layer.visible)
            .map(|(name, layer)| (name, &layer.entities))
            .collect()
    }

    /// Translate all entities
    pub fn translate_all(&mut self, dx: f64, dy: f64) {
        for layer in self.layers.values_mut() {
            for entity in layer.entities.values_mut() {
                entity.translate(dx, dy);
            }
        }
    }

    /// Rotate all entities
    pub fn rotate_all(&mut self, angle: f64, center: &DVec2) {
        for layer in self.layers.values_mut() {
            for entity in layer.entities.values_mut() {
                entity.rotate(angle, center);
            }
        }
    }

    /// Get document units
    pub fn units(&self) -> &str {
        &self.units
    }

    /// Set document units
    pub fn set_units(&mut self, units: &str) {
        self.units = units.to_string();
    }

    /// Get document precision
    pub fn precision(&self) -> u8 {
        self.precision
    }

    /// Set document precision
    pub fn set_precision(&mut self, precision: u8) {
        self.precision = precision;
    }

    /// Remove a layer by name
    pub fn remove_layer(&mut self, name: &str) -> CadResult<()> {
        if self.layers.remove(name).is_none() {
            return Err(CadError::LayerNotFound(name.to_string()));
        }
        Ok(())
    }

    /// Remove an entity from a specific layer
    pub fn remove_entity(&mut self, entity_id: &str, layer_name: &str) -> CadResult<()> {
        if let Some(layer) = self.layers.get_mut(layer_name) {
            layer.remove_entity(entity_id)
        } else {
            Err(CadError::LayerNotFound(layer_name.to_string()))
        }
    }

    /// Get total number of entities in the document
    pub fn entities_count(&self) -> usize {
        self.layers.values().map(|layer| layer.entities.len()).sum()
    }
}