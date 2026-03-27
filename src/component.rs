use crate::bbox::BoundingBox;
use crate::constraint::Rotation;
use crate::grid::{GridCoord, GridPoint};
use pyo3::prelude::*;

/// A named feature point on a component (pin, pad, anchor, etc.)
#[derive(Debug, Clone)]
pub struct Feature {
    pub name: String,
    pub offset: GridPoint, // relative to component origin (top-left, pre-rotation)
}

/// A component definition (template, not yet placed).
#[derive(Debug, Clone)]
pub struct ComponentDef {
    pub type_name: String,
    pub width: GridCoord,
    pub height: GridCoord,
    pub features: Vec<Feature>,
    pub svg_template_id: String,
}

impl ComponentDef {
    /// Get the bounding box at origin (pre-rotation).
    pub fn bbox_at_origin(&self) -> BoundingBox {
        BoundingBox::from_origin_size(GridPoint::origin(), self.width, self.height)
    }

    /// Get the width and height after rotation.
    pub fn rotated_size(&self, rotation: Rotation) -> (GridCoord, GridCoord) {
        match rotation {
            Rotation::R0 | Rotation::R180 => (self.width, self.height),
            Rotation::R90 | Rotation::R270 => (self.height, self.width),
        }
    }

    /// Transform a feature offset by rotation.
    /// Rotation is clockwise around the component's center.
    pub fn rotate_feature_offset(&self, offset: GridPoint, rotation: Rotation) -> GridPoint {
        let w = self.width;
        let h = self.height;
        match rotation {
            Rotation::R0 => offset,
            Rotation::R90 => {
                // (x, y) -> (h - y, x) — then the component is h×w
                GridPoint::new(h - offset.y, offset.x)
            }
            Rotation::R180 => {
                // (x, y) -> (w - x, h - y)
                GridPoint::new(w - offset.x, h - offset.y)
            }
            Rotation::R270 => {
                // (x, y) -> (y, w - x) — then the component is h×w
                GridPoint::new(offset.y, w - offset.x)
            }
        }
    }

    /// Find a feature by name.
    pub fn find_feature(&self, name: &str) -> Option<&Feature> {
        self.features.iter().find(|f| f.name == name)
    }

    /// Get all feature names.
    pub fn feature_names(&self) -> Vec<String> {
        self.features.iter().map(|f| f.name.clone()).collect()
    }
}

// -- PyO3 wrappers --

#[pyclass(name = "Feature", frozen)]
#[derive(Clone)]
pub struct PyFeature {
    pub inner: Feature,
}

#[pymethods]
impl PyFeature {
    #[getter]
    fn name(&self) -> &str {
        &self.inner.name
    }

    #[getter]
    fn x_mm(&self) -> f64 {
        self.inner.offset.x.to_mm()
    }

    #[getter]
    fn y_mm(&self) -> f64 {
        self.inner.offset.y.to_mm()
    }

    fn __repr__(&self) -> String {
        format!(
            "Feature('{}', x={}, y={})",
            self.inner.name, self.inner.offset.x, self.inner.offset.y
        )
    }
}

#[pyclass(name = "ComponentDef", frozen)]
#[derive(Clone)]
pub struct PyComponentDef {
    pub inner: ComponentDef,
}

#[pymethods]
impl PyComponentDef {
    #[getter]
    fn type_name(&self) -> &str {
        &self.inner.type_name
    }

    #[getter]
    fn width_mm(&self) -> f64 {
        self.inner.width.to_mm()
    }

    #[getter]
    fn height_mm(&self) -> f64 {
        self.inner.height.to_mm()
    }

    #[getter]
    fn features(&self) -> Vec<PyFeature> {
        self.inner
            .features
            .iter()
            .map(|f| PyFeature { inner: f.clone() })
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "ComponentDef('{}', {}mm x {}mm, {} features)",
            self.inner.type_name,
            self.inner.width.to_mm(),
            self.inner.height.to_mm(),
            self.inner.features.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_component() -> ComponentDef {
        ComponentDef {
            type_name: "test".into(),
            width: GridCoord::from_mm(4.0),
            height: GridCoord::from_mm(2.0),
            features: vec![
                Feature {
                    name: "pin_1".into(),
                    offset: GridPoint::from_mm(0.0, 1.0),
                },
                Feature {
                    name: "pin_2".into(),
                    offset: GridPoint::from_mm(4.0, 1.0),
                },
            ],
            svg_template_id: "test".into(),
        }
    }

    #[test]
    fn test_rotated_size() {
        let comp = test_component();
        let (w, h) = comp.rotated_size(Rotation::R0);
        assert_eq!(w.to_mm(), 4.0);
        assert_eq!(h.to_mm(), 2.0);

        let (w, h) = comp.rotated_size(Rotation::R90);
        assert_eq!(w.to_mm(), 2.0);
        assert_eq!(h.to_mm(), 4.0);
    }

    #[test]
    fn test_rotate_feature_offset() {
        let comp = test_component();
        // pin_1 at (0, 1) rotated 90° CW should be at (2-1, 0) = (1, 0)
        let rotated = comp.rotate_feature_offset(GridPoint::from_mm(0.0, 1.0), Rotation::R90);
        assert_eq!(rotated.x.to_mm(), 1.0);
        assert_eq!(rotated.y.to_mm(), 0.0);
    }
}
