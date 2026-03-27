use crate::bbox::BoundingBox;
use crate::component::ComponentDef;
use crate::constraint::Rotation;
use crate::grid::GridPoint;
use pyo3::prelude::*;

/// A component that has been placed on the board.
#[derive(Debug, Clone)]
pub struct PlacedComponent {
    pub id: String,
    pub def: ComponentDef,
    pub position: GridPoint,          // top-left origin after placement
    pub rotation: Rotation,
    pub world_bbox: BoundingBox,      // bbox in world coordinates
    pub world_features: Vec<(String, GridPoint)>, // features in world coordinates
}

impl PlacedComponent {
    /// Create a placed component from a definition, position, and rotation.
    pub fn new(
        id: String,
        def: ComponentDef,
        position: GridPoint,
        rotation: Rotation,
    ) -> Self {
        let (w, h) = def.rotated_size(rotation);
        let world_bbox = BoundingBox::from_origin_size(position, w, h);

        let world_features = def
            .features
            .iter()
            .map(|f| {
                let rotated = def.rotate_feature_offset(f.offset, rotation);
                let world = GridPoint::new(position.x + rotated.x, position.y + rotated.y);
                (f.name.clone(), world)
            })
            .collect();

        Self {
            id,
            def,
            position,
            rotation,
            world_bbox,
            world_features,
        }
    }
}

// -- PyO3 wrapper --

#[pyclass(name = "PlacedComponent", frozen)]
#[derive(Clone)]
pub struct PyPlacedComponent {
    pub inner: PlacedComponent,
}

#[pymethods]
impl PyPlacedComponent {
    #[getter]
    fn id(&self) -> &str {
        &self.inner.id
    }

    #[getter]
    fn type_name(&self) -> &str {
        &self.inner.def.type_name
    }

    #[getter]
    fn x_mm(&self) -> f64 {
        self.inner.position.x.to_mm()
    }

    #[getter]
    fn y_mm(&self) -> f64 {
        self.inner.position.y.to_mm()
    }

    #[getter]
    fn width_mm(&self) -> f64 {
        self.inner.world_bbox.width().to_mm()
    }

    #[getter]
    fn height_mm(&self) -> f64 {
        self.inner.world_bbox.height().to_mm()
    }

    #[getter]
    fn rotation(&self) -> String {
        format!("{:?}", self.inner.rotation)
    }

    #[getter]
    fn features(&self) -> Vec<(String, f64, f64)> {
        self.inner
            .world_features
            .iter()
            .map(|(name, pos)| (name.clone(), pos.x.to_mm(), pos.y.to_mm()))
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "PlacedComponent('{}', type='{}', pos=({:.2}, {:.2}), rot={:?})",
            self.inner.id,
            self.inner.def.type_name,
            self.inner.position.x.to_mm(),
            self.inner.position.y.to_mm(),
            self.inner.rotation,
        )
    }
}
