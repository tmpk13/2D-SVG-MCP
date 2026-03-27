use crate::bbox::BoundingBox;
use crate::grid::GridPoint;
use pyo3::exceptions::PyValueError;
use pyo3::PyErr;
use std::fmt;

#[derive(Debug, Clone)]
pub struct Location {
    pub component_id: String,
    pub component_type: String,
    pub position: GridPoint,
    pub bbox: BoundingBox,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" ({}) at {} {}",
            self.component_id, self.component_type, self.position, self.bbox
        )
    }
}

#[derive(Debug, Clone)]
pub enum SpatialError {
    Overlap {
        placed: Location,
        existing: Location,
        overlap_bbox: BoundingBox,
    },
    AnchorNotFound {
        anchor_id: String,
        available: Vec<String>,
    },
    FeatureNotFound {
        component_id: String,
        component_type: String,
        feature_name: String,
        available_features: Vec<String>,
    },
    ComponentTypeNotFound {
        type_name: String,
        available_types: Vec<String>,
    },
    DuplicateId {
        id: String,
    },
    OutOfBounds {
        component: Location,
        board_bounds: BoundingBox,
    },
    InvalidMargin {
        margin_mm: f64,
        reason: String,
    },
}

impl SpatialError {
    fn error_code(&self) -> &'static str {
        match self {
            Self::Overlap { .. } => "E001",
            Self::AnchorNotFound { .. } => "E002",
            Self::FeatureNotFound { .. } => "E003",
            Self::ComponentTypeNotFound { .. } => "E004",
            Self::DuplicateId { .. } => "E005",
            Self::OutOfBounds { .. } => "E006",
            Self::InvalidMargin { .. } => "E007",
        }
    }

    fn title(&self) -> &'static str {
        match self {
            Self::Overlap { .. } => "component overlap detected",
            Self::AnchorNotFound { .. } => "anchor component not found",
            Self::FeatureNotFound { .. } => "feature not found on component",
            Self::ComponentTypeNotFound { .. } => "component type not registered",
            Self::DuplicateId { .. } => "duplicate component ID",
            Self::OutOfBounds { .. } => "component out of board bounds",
            Self::InvalidMargin { .. } => "invalid margin value",
        }
    }
}

impl fmt::Display for SpatialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "error[{}]: {}", self.error_code(), self.title())?;
        writeln!(f, "  --> board")?;
        writeln!(f, "  |")?;

        match self {
            Self::Overlap {
                placed,
                existing,
                overlap_bbox,
            } => {
                writeln!(f, "  | placing {placed}")?;
                writeln!(f, "  | overlaps with {existing}")?;
                writeln!(f, "  |")?;
                writeln!(f, "  = overlap region: {overlap_bbox}")?;

                // Calculate minimum move distances for help
                let dx_right = existing.bbox.right() - placed.bbox.left();
                let dx_left = placed.bbox.right() - existing.bbox.left();
                let dy_down = existing.bbox.bottom() - placed.bbox.top();
                let dy_up = placed.bbox.bottom() - existing.bbox.top();

                let min_move = dx_right
                    .ticks()
                    .min(dx_left.ticks())
                    .min(dy_down.ticks())
                    .min(dy_up.ticks());

                if min_move == dx_right.ticks() {
                    write!(
                        f,
                        "  = help: move \"{}\" at least {} to the right",
                        placed.component_id, dx_right
                    )?;
                } else if min_move == dx_left.ticks() {
                    write!(
                        f,
                        "  = help: move \"{}\" at least {} to the left",
                        placed.component_id, dx_left
                    )?;
                } else if min_move == dy_down.ticks() {
                    write!(
                        f,
                        "  = help: move \"{}\" at least {} downward",
                        placed.component_id, dy_down
                    )?;
                } else {
                    write!(
                        f,
                        "  = help: move \"{}\" at least {} upward",
                        placed.component_id, dy_up
                    )?;
                }
            }
            Self::AnchorNotFound {
                anchor_id,
                available,
            } => {
                writeln!(f, "  | anchor component \"{anchor_id}\" not found on board")?;
                writeln!(f, "  |")?;
                if available.is_empty() {
                    write!(f, "  = help: no components have been placed yet")?;
                } else {
                    write!(
                        f,
                        "  = help: available components: {}",
                        available.join(", ")
                    )?;
                }
            }
            Self::FeatureNotFound {
                component_id,
                component_type,
                feature_name,
                available_features,
            } => {
                writeln!(
                    f,
                    "  | feature \"{feature_name}\" not found on \"{component_id}\" ({component_type})"
                )?;
                writeln!(f, "  |")?;
                write!(
                    f,
                    "  = help: available features: {}",
                    available_features.join(", ")
                )?;
            }
            Self::ComponentTypeNotFound {
                type_name,
                available_types,
            } => {
                writeln!(f, "  | component type \"{type_name}\" is not registered")?;
                writeln!(f, "  |")?;
                write!(
                    f,
                    "  = help: available types: {}",
                    available_types.join(", ")
                )?;
            }
            Self::DuplicateId { id } => {
                writeln!(f, "  | component \"{id}\" already exists on the board")?;
                writeln!(f, "  |")?;
                write!(
                    f,
                    "  = help: use a different ID, or remove \"{id}\" first"
                )?;
            }
            Self::OutOfBounds {
                component,
                board_bounds,
            } => {
                writeln!(f, "  | {component}")?;
                writeln!(f, "  | extends beyond board bounds {board_bounds}")?;
                writeln!(f, "  |")?;
                write!(
                    f,
                    "  = help: move the component within the board boundaries"
                )?;
            }
            Self::InvalidMargin { margin_mm, reason } => {
                writeln!(f, "  | margin {margin_mm}mm is invalid: {reason}")?;
                writeln!(f, "  |")?;
                write!(f, "  = help: use a non-negative margin value")?;
            }
        }

        Ok(())
    }
}

impl From<SpatialError> for PyErr {
    fn from(e: SpatialError) -> PyErr {
        PyValueError::new_err(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::GridCoord;

    #[test]
    fn test_overlap_error_display() {
        let err = SpatialError::Overlap {
            placed: Location {
                component_id: "R2".into(),
                component_type: "resistor_0805".into(),
                position: GridPoint::from_mm(5.0, 10.0),
                bbox: BoundingBox::from_origin_size(
                    GridPoint::from_mm(5.0, 10.0),
                    GridCoord::from_mm(2.0),
                    GridCoord::from_mm(1.25),
                ),
            },
            existing: Location {
                component_id: "R1".into(),
                component_type: "resistor_0805".into(),
                position: GridPoint::from_mm(4.0, 10.0),
                bbox: BoundingBox::from_origin_size(
                    GridPoint::from_mm(4.0, 10.0),
                    GridCoord::from_mm(2.0),
                    GridCoord::from_mm(1.25),
                ),
            },
            overlap_bbox: BoundingBox::from_origin_size(
                GridPoint::from_mm(5.0, 10.0),
                GridCoord::from_mm(1.0),
                GridCoord::from_mm(1.25),
            ),
        };
        let msg = err.to_string();
        assert!(msg.contains("E001"));
        assert!(msg.contains("overlap"));
        assert!(msg.contains("R2"));
        assert!(msg.contains("R1"));
        assert!(msg.contains("help"));
    }

    #[test]
    fn test_feature_not_found_display() {
        let err = SpatialError::FeatureNotFound {
            component_id: "U1".into(),
            component_type: "ic_dip8".into(),
            feature_name: "pin_99".into(),
            available_features: vec!["pin_1".into(), "pin_2".into(), "pin_8".into()],
        };
        let msg = err.to_string();
        assert!(msg.contains("E003"));
        assert!(msg.contains("pin_99"));
        assert!(msg.contains("pin_1, pin_2, pin_8"));
    }
}
