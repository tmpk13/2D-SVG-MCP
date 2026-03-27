use crate::bbox::BoundingBox;
use crate::error::{Location, SpatialError};
use crate::placement::PlacedComponent;
use indexmap::IndexMap;

/// Check if a candidate bounding box overlaps any existing component.
pub fn check_overlap(
    candidate_id: &str,
    candidate_type: &str,
    candidate_position: crate::grid::GridPoint,
    candidate_bbox: &BoundingBox,
    existing: &IndexMap<String, PlacedComponent>,
) -> Result<(), SpatialError> {
    for (id, comp) in existing {
        if let Some(overlap_bbox) = candidate_bbox.intersection(&comp.world_bbox) {
            return Err(SpatialError::Overlap {
                placed: Location {
                    component_id: candidate_id.to_string(),
                    component_type: candidate_type.to_string(),
                    position: candidate_position,
                    bbox: *candidate_bbox,
                },
                existing: Location {
                    component_id: id.clone(),
                    component_type: comp.def.type_name.clone(),
                    position: comp.position,
                    bbox: comp.world_bbox,
                },
                overlap_bbox,
            });
        }
    }
    Ok(())
}

/// Check if a bounding box is within board bounds.
pub fn check_bounds(
    component_id: &str,
    component_type: &str,
    position: crate::grid::GridPoint,
    component_bbox: &BoundingBox,
    board_bounds: &BoundingBox,
) -> Result<(), SpatialError> {
    if !board_bounds.contains_bbox(component_bbox) {
        return Err(SpatialError::OutOfBounds {
            component: Location {
                component_id: component_id.to_string(),
                component_type: component_type.to_string(),
                position,
                bbox: *component_bbox,
            },
            board_bounds: *board_bounds,
        });
    }
    Ok(())
}
