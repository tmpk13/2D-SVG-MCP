use crate::component::ComponentDef;
use crate::constraint::{Alignment, PlacementConstraint, Rotation, Side};
use crate::error::SpatialError;
use crate::grid::{GridCoord, GridPoint};
use crate::placement::PlacedComponent;
use indexmap::IndexMap;

/// Resolve a placement constraint into a concrete top-left GridPoint.
pub fn resolve_placement(
    candidate_id: &str,
    constraint: &PlacementConstraint,
    def: &ComponentDef,
    rotation: Rotation,
    existing: &IndexMap<String, PlacedComponent>,
) -> Result<GridPoint, SpatialError> {
    match constraint {
        PlacementConstraint::Absolute { position } => Ok(*position),

        PlacementConstraint::RelativeTo {
            anchor_id,
            side,
            margin,
            alignment,
        } => {
            let anchor = existing.get(anchor_id).ok_or_else(|| {
                SpatialError::AnchorNotFound {
                    anchor_id: anchor_id.clone(),
                    available: existing.keys().cloned().collect(),
                }
            })?;

            let (comp_w, comp_h) = def.rotated_size(rotation);
            let anchor_bbox = &anchor.world_bbox;

            // Compute primary axis position based on side
            let (x, y) = match side {
                Side::Right => {
                    let x = anchor_bbox.right() + *margin;
                    let y = align_perpendicular(
                        *alignment,
                        anchor_bbox.top(),
                        anchor_bbox.bottom(),
                        comp_h,
                    );
                    (x, y)
                }
                Side::Left => {
                    let x = anchor_bbox.left() - *margin - comp_w;
                    let y = align_perpendicular(
                        *alignment,
                        anchor_bbox.top(),
                        anchor_bbox.bottom(),
                        comp_h,
                    );
                    (x, y)
                }
                Side::Bottom => {
                    let y = anchor_bbox.bottom() + *margin;
                    let x = align_perpendicular(
                        *alignment,
                        anchor_bbox.left(),
                        anchor_bbox.right(),
                        comp_w,
                    );
                    (x, y)
                }
                Side::Top => {
                    let y = anchor_bbox.top() - *margin - comp_h;
                    let x = align_perpendicular(
                        *alignment,
                        anchor_bbox.left(),
                        anchor_bbox.right(),
                        comp_w,
                    );
                    (x, y)
                }
            };

            Ok(GridPoint::new(x, y))
        }

        PlacementConstraint::FeatureAlign {
            self_feature,
            anchor_id,
            anchor_feature,
        } => {
            let anchor = existing.get(anchor_id).ok_or_else(|| {
                SpatialError::AnchorNotFound {
                    anchor_id: anchor_id.clone(),
                    available: existing.keys().cloned().collect(),
                }
            })?;

            // Find anchor feature world position
            let anchor_feat_pos = anchor
                .world_features
                .iter()
                .find(|(name, _)| name == anchor_feature)
                .map(|(_, pos)| *pos)
                .ok_or_else(|| SpatialError::FeatureNotFound {
                    component_id: anchor_id.clone(),
                    component_type: anchor.def.type_name.clone(),
                    feature_name: anchor_feature.clone(),
                    available_features: anchor
                        .world_features
                        .iter()
                        .map(|(n, _)| n.clone())
                        .collect(),
                })?;

            // Find self feature offset (pre-rotation)
            let self_feat = def.find_feature(self_feature).ok_or_else(|| {
                SpatialError::FeatureNotFound {
                    component_id: candidate_id.to_string(),
                    component_type: def.type_name.clone(),
                    feature_name: self_feature.clone(),
                    available_features: def.feature_names(),
                }
            })?;

            // Apply rotation to the feature offset
            let rotated_offset = def.rotate_feature_offset(self_feat.offset, rotation);

            // Position = anchor_feature_world_pos - rotated_self_feature_offset
            Ok(GridPoint::new(
                anchor_feat_pos.x - rotated_offset.x,
                anchor_feat_pos.y - rotated_offset.y,
            ))
        }
    }
}

/// Align a component along the perpendicular axis.
/// `start` and `end` are the anchor's edges on the perpendicular axis.
/// `size` is the component's size on the perpendicular axis.
fn align_perpendicular(
    alignment: Alignment,
    start: GridCoord,
    end: GridCoord,
    size: GridCoord,
) -> GridCoord {
    match alignment {
        Alignment::Start => start,
        Alignment::End => end - size,
        Alignment::Center => {
            let anchor_mid = (start.ticks() + end.ticks()) / 2;
            GridCoord::from_ticks(anchor_mid - size.ticks() / 2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bbox::BoundingBox;
    use crate::component::Feature;

    fn make_anchor() -> PlacedComponent {
        let def = ComponentDef {
            type_name: "anchor".into(),
            width: GridCoord::from_mm(4.0),
            height: GridCoord::from_mm(2.0),
            features: vec![Feature {
                name: "pin_1".into(),
                offset: GridPoint::from_mm(0.0, 1.0),
            }],
            svg_template_id: "anchor".into(),
        };
        PlacedComponent {
            id: "A1".into(),
            def: def.clone(),
            position: GridPoint::from_mm(10.0, 10.0),
            rotation: Rotation::R0,
            world_bbox: BoundingBox::from_origin_size(
                GridPoint::from_mm(10.0, 10.0),
                GridCoord::from_mm(4.0),
                GridCoord::from_mm(2.0),
            ),
            world_features: vec![("pin_1".into(), GridPoint::from_mm(10.0, 11.0))],
        }
    }

    #[test]
    fn test_resolve_relative_right_center() {
        let mut existing = IndexMap::new();
        existing.insert("A1".into(), make_anchor());

        let def = ComponentDef {
            type_name: "test".into(),
            width: GridCoord::from_mm(2.0),
            height: GridCoord::from_mm(2.0),
            features: vec![],
            svg_template_id: "test".into(),
        };

        let constraint = PlacementConstraint::RelativeTo {
            anchor_id: "A1".into(),
            side: Side::Right,
            margin: GridCoord::from_mm(1.0),
            alignment: Alignment::Center,
        };

        let pos = resolve_placement("test", &constraint, &def, Rotation::R0, &existing).unwrap();
        // Anchor right edge is 14.0, + 1.0 margin = 15.0
        assert_eq!(pos.x.to_mm(), 15.0);
        // Anchor vertical center is 11.0, component height 2.0, so top = 10.0
        assert_eq!(pos.y.to_mm(), 10.0);
    }

    #[test]
    fn test_resolve_feature_align() {
        let mut existing = IndexMap::new();
        existing.insert("A1".into(), make_anchor());

        let def = ComponentDef {
            type_name: "test".into(),
            width: GridCoord::from_mm(3.0),
            height: GridCoord::from_mm(2.0),
            features: vec![Feature {
                name: "pin_1".into(),
                offset: GridPoint::from_mm(1.5, 1.0),
            }],
            svg_template_id: "test".into(),
        };

        let constraint = PlacementConstraint::FeatureAlign {
            self_feature: "pin_1".into(),
            anchor_id: "A1".into(),
            anchor_feature: "pin_1".into(),
        };

        let pos = resolve_placement("test", &constraint, &def, Rotation::R0, &existing).unwrap();
        // Anchor pin_1 is at (10.0, 11.0)
        // Self pin_1 offset is (1.5, 1.0)
        // So position = (10.0 - 1.5, 11.0 - 1.0) = (8.5, 10.0)
        assert_eq!(pos.x.to_mm(), 8.5);
        assert_eq!(pos.y.to_mm(), 10.0);
    }
}
