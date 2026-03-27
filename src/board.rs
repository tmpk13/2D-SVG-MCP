use crate::bbox::BoundingBox;
use crate::component::{ComponentDef, Feature, PyComponentDef};
use crate::constraint::{Alignment, PlacementConstraint, Rotation, Side};
use crate::error::SpatialError;
use crate::grid::{GridCoord, GridPoint};
use crate::overlap::{check_bounds, check_overlap};
use crate::placement::{PlacedComponent, PyPlacedComponent};
use crate::solver::resolve_placement;
use indexmap::IndexMap;
use pyo3::prelude::*;

#[pyclass(name = "Board")]
pub struct PyBoard {
    components: IndexMap<String, PlacedComponent>,
    component_defs: IndexMap<String, ComponentDef>,
    bounds: Option<BoundingBox>,
}

#[pymethods]
impl PyBoard {
    #[new]
    #[pyo3(signature = (width_mm=None, height_mm=None))]
    fn new(width_mm: Option<f64>, height_mm: Option<f64>) -> Self {
        let bounds = match (width_mm, height_mm) {
            (Some(w), Some(h)) => Some(BoundingBox::from_origin_size(
                GridPoint::origin(),
                GridCoord::from_mm(w),
                GridCoord::from_mm(h),
            )),
            _ => None,
        };
        Self {
            components: IndexMap::new(),
            component_defs: IndexMap::new(),
            bounds,
        }
    }

    /// Register a component definition.
    fn register_component(
        &mut self,
        type_name: String,
        width_mm: f64,
        height_mm: f64,
        features: Vec<(String, f64, f64)>,
        svg_template_id: String,
    ) -> PyResult<()> {
        let def = ComponentDef {
            type_name: type_name.clone(),
            width: GridCoord::from_mm(width_mm),
            height: GridCoord::from_mm(height_mm),
            features: features
                .into_iter()
                .map(|(name, x, y)| Feature {
                    name,
                    offset: GridPoint::from_mm(x, y),
                })
                .collect(),
            svg_template_id,
        };
        self.component_defs.insert(type_name, def);
        Ok(())
    }

    /// Place a component at an absolute position.
    #[pyo3(signature = (id, component_type, x_mm, y_mm, rotation="R0"))]
    fn place_absolute(
        &mut self,
        id: String,
        component_type: String,
        x_mm: f64,
        y_mm: f64,
        rotation: &str,
    ) -> PyResult<PyPlacedComponent> {
        let rot = parse_rotation(rotation)?;
        let def = self.get_def(&component_type)?;
        self.check_duplicate_id(&id)?;

        let constraint = PlacementConstraint::Absolute {
            position: GridPoint::from_mm(x_mm, y_mm),
        };

        let position = resolve_placement(&id, &constraint, &def, rot, &self.components)?;
        let placed = PlacedComponent::new(id.clone(), def, position, rot);

        self.validate_and_insert(placed)
    }

    /// Place a component relative to another.
    #[pyo3(signature = (id, component_type, anchor_id, side, margin_mm=1.0, alignment="center", rotation="R0"))]
    fn place_relative(
        &mut self,
        id: String,
        component_type: String,
        anchor_id: String,
        side: &str,
        margin_mm: f64,
        alignment: &str,
        rotation: &str,
    ) -> PyResult<PyPlacedComponent> {
        let rot = parse_rotation(rotation)?;
        let s = parse_side(side)?;
        let align = parse_alignment(alignment)?;
        let def = self.get_def(&component_type)?;
        self.check_duplicate_id(&id)?;

        if margin_mm < 0.0 {
            return Err(SpatialError::InvalidMargin {
                margin_mm,
                reason: "margin must be non-negative".into(),
            }
            .into());
        }

        let constraint = PlacementConstraint::RelativeTo {
            anchor_id,
            side: s,
            margin: GridCoord::from_mm(margin_mm),
            alignment: align,
        };

        let position = resolve_placement(&id, &constraint, &def, rot, &self.components)?;
        let placed = PlacedComponent::new(id.clone(), def, position, rot);

        self.validate_and_insert(placed)
    }

    /// Place a component by aligning features.
    #[pyo3(signature = (id, component_type, self_feature, anchor_id, anchor_feature, rotation="R0"))]
    fn place_feature_align(
        &mut self,
        id: String,
        component_type: String,
        self_feature: String,
        anchor_id: String,
        anchor_feature: String,
        rotation: &str,
    ) -> PyResult<PyPlacedComponent> {
        let rot = parse_rotation(rotation)?;
        let def = self.get_def(&component_type)?;
        self.check_duplicate_id(&id)?;

        let constraint = PlacementConstraint::FeatureAlign {
            self_feature,
            anchor_id,
            anchor_feature,
        };

        let position = resolve_placement(&id, &constraint, &def, rot, &self.components)?;
        let placed = PlacedComponent::new(id.clone(), def, position, rot);

        self.validate_and_insert(placed)
    }

    /// Remove a placed component.
    fn remove_component(&mut self, id: &str) -> PyResult<PyPlacedComponent> {
        self.components
            .shift_remove(id)
            .map(|c| PyPlacedComponent { inner: c })
            .ok_or_else(|| {
                SpatialError::AnchorNotFound {
                    anchor_id: id.to_string(),
                    available: self.components.keys().cloned().collect(),
                }
                .into()
            })
    }

    /// List all placed component IDs.
    fn list_components(&self) -> Vec<String> {
        self.components.keys().cloned().collect()
    }

    /// Get a placed component by ID.
    fn get_component(&self, id: &str) -> PyResult<PyPlacedComponent> {
        self.components
            .get(id)
            .map(|c| PyPlacedComponent { inner: c.clone() })
            .ok_or_else(|| {
                SpatialError::AnchorNotFound {
                    anchor_id: id.to_string(),
                    available: self.components.keys().cloned().collect(),
                }
                .into()
            })
    }

    /// List all registered component type names.
    fn list_component_types(&self) -> Vec<String> {
        self.component_defs.keys().cloned().collect()
    }

    /// Get a component definition by type name.
    fn get_component_def(&self, type_name: &str) -> PyResult<PyComponentDef> {
        self.component_defs
            .get(type_name)
            .map(|d| PyComponentDef { inner: d.clone() })
            .ok_or_else(|| {
                SpatialError::ComponentTypeNotFound {
                    type_name: type_name.to_string(),
                    available_types: self.component_defs.keys().cloned().collect(),
                }
                .into()
            })
    }

    /// Export all placed components as a list of PyPlacedComponent.
    fn export_components(&self) -> Vec<PyPlacedComponent> {
        self.components
            .values()
            .map(|c| PyPlacedComponent { inner: c.clone() })
            .collect()
    }

    /// Clear the board.
    #[pyo3(signature = (width_mm=None, height_mm=None))]
    fn clear(&mut self, width_mm: Option<f64>, height_mm: Option<f64>) {
        self.components.clear();
        if let (Some(w), Some(h)) = (width_mm, height_mm) {
            self.bounds = Some(BoundingBox::from_origin_size(
                GridPoint::origin(),
                GridCoord::from_mm(w),
                GridCoord::from_mm(h),
            ));
        }
    }
}

impl PyBoard {
    fn get_def(&self, type_name: &str) -> Result<ComponentDef, SpatialError> {
        self.component_defs
            .get(type_name)
            .cloned()
            .ok_or_else(|| SpatialError::ComponentTypeNotFound {
                type_name: type_name.to_string(),
                available_types: self.component_defs.keys().cloned().collect(),
            })
    }

    fn check_duplicate_id(&self, id: &str) -> Result<(), SpatialError> {
        if self.components.contains_key(id) {
            Err(SpatialError::DuplicateId { id: id.to_string() })
        } else {
            Ok(())
        }
    }

    fn validate_and_insert(
        &mut self,
        placed: PlacedComponent,
    ) -> PyResult<PyPlacedComponent> {
        // Check overlap
        check_overlap(
            &placed.id,
            &placed.def.type_name,
            placed.position,
            &placed.world_bbox,
            &self.components,
        )?;

        // Check bounds
        if let Some(bounds) = &self.bounds {
            check_bounds(
                &placed.id,
                &placed.def.type_name,
                placed.position,
                &placed.world_bbox,
                bounds,
            )?;
        }

        let py_comp = PyPlacedComponent {
            inner: placed.clone(),
        };
        self.components.insert(placed.id.clone(), placed);
        Ok(py_comp)
    }
}

// -- Parsing helpers --

fn parse_rotation(s: &str) -> PyResult<Rotation> {
    Rotation::from_str(s).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid rotation '{}', expected: R0, R90, R180, R270",
            s
        ))
    })
}

fn parse_side(s: &str) -> PyResult<Side> {
    Side::from_str(s).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid side '{}', expected: top, bottom, left, right",
            s
        ))
    })
}

fn parse_alignment(s: &str) -> PyResult<Alignment> {
    Alignment::from_str(s).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "invalid alignment '{}', expected: start, center, end",
            s
        ))
    })
}
