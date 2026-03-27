use crate::grid::{GridCoord, GridPoint};
use std::fmt;

/// Axis-aligned bounding box on the grid.
/// Invariant: min.x <= max.x, min.y <= max.y.
/// SVG convention: Y increases downward, so min is top-left, max is bottom-right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoundingBox {
    pub min: GridPoint,
    pub max: GridPoint,
}

impl BoundingBox {
    /// Create a bounding box, normalizing so min <= max on each axis.
    pub fn new(a: GridPoint, b: GridPoint) -> Self {
        Self {
            min: GridPoint::new(a.x.min(b.x), a.y.min(b.y)),
            max: GridPoint::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    /// Create from origin + dimensions (width, height in grid coords).
    pub fn from_origin_size(origin: GridPoint, width: GridCoord, height: GridCoord) -> Self {
        Self {
            min: origin,
            max: GridPoint::new(origin.x + width, origin.y + height),
        }
    }

    pub fn width(&self) -> GridCoord {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> GridCoord {
        self.max.y - self.min.y
    }

    pub fn center(&self) -> GridPoint {
        GridPoint::new(
            GridCoord::from_ticks((self.min.x.ticks() + self.max.x.ticks()) / 2),
            GridCoord::from_ticks((self.min.y.ticks() + self.max.y.ticks()) / 2),
        )
    }

    pub fn overlaps(&self, other: &BoundingBox) -> bool {
        self.min.x.ticks() < other.max.x.ticks()
            && self.max.x.ticks() > other.min.x.ticks()
            && self.min.y.ticks() < other.max.y.ticks()
            && self.max.y.ticks() > other.min.y.ticks()
    }

    /// Returns the overlap region, or None if no overlap.
    pub fn intersection(&self, other: &BoundingBox) -> Option<BoundingBox> {
        if !self.overlaps(other) {
            return None;
        }
        Some(BoundingBox {
            min: GridPoint::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y)),
            max: GridPoint::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y)),
        })
    }

    pub fn contains_point(&self, p: GridPoint) -> bool {
        p.x.ticks() >= self.min.x.ticks()
            && p.x.ticks() <= self.max.x.ticks()
            && p.y.ticks() >= self.min.y.ticks()
            && p.y.ticks() <= self.max.y.ticks()
    }

    /// Returns true if `self` fully contains `other`.
    pub fn contains_bbox(&self, other: &BoundingBox) -> bool {
        self.min.x.ticks() <= other.min.x.ticks()
            && self.max.x.ticks() >= other.max.x.ticks()
            && self.min.y.ticks() <= other.min.y.ticks()
            && self.max.y.ticks() >= other.max.y.ticks()
    }

    pub fn translate(&self, dx: GridCoord, dy: GridCoord) -> Self {
        Self {
            min: self.min.translate(dx, dy),
            max: self.max.translate(dx, dy),
        }
    }

    pub fn left(&self) -> GridCoord {
        self.min.x
    }

    pub fn right(&self) -> GridCoord {
        self.max.x
    }

    pub fn top(&self) -> GridCoord {
        self.min.y
    }

    pub fn bottom(&self) -> GridCoord {
        self.max.y
    }
}

impl fmt::Display for BoundingBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{} to {}, size {} x {}]",
            self.min,
            self.max,
            self.width(),
            self.height()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bbox_overlap() {
        let a = BoundingBox::from_origin_size(
            GridPoint::from_mm(0.0, 0.0),
            GridCoord::from_mm(2.0),
            GridCoord::from_mm(2.0),
        );
        let b = BoundingBox::from_origin_size(
            GridPoint::from_mm(1.0, 1.0),
            GridCoord::from_mm(2.0),
            GridCoord::from_mm(2.0),
        );
        assert!(a.overlaps(&b));

        let inter = a.intersection(&b).unwrap();
        assert_eq!(inter.min, GridPoint::from_mm(1.0, 1.0));
        assert_eq!(inter.max, GridPoint::from_mm(2.0, 2.0));
    }

    #[test]
    fn test_bbox_no_overlap() {
        let a = BoundingBox::from_origin_size(
            GridPoint::from_mm(0.0, 0.0),
            GridCoord::from_mm(2.0),
            GridCoord::from_mm(2.0),
        );
        let b = BoundingBox::from_origin_size(
            GridPoint::from_mm(2.0, 0.0),
            GridCoord::from_mm(2.0),
            GridCoord::from_mm(2.0),
        );
        // Touching edges are NOT overlap (strict inequality)
        assert!(!a.overlaps(&b));
        assert!(a.intersection(&b).is_none());
    }

    #[test]
    fn test_bbox_contains() {
        let outer = BoundingBox::from_origin_size(
            GridPoint::from_mm(0.0, 0.0),
            GridCoord::from_mm(10.0),
            GridCoord::from_mm(10.0),
        );
        let inner = BoundingBox::from_origin_size(
            GridPoint::from_mm(1.0, 1.0),
            GridCoord::from_mm(2.0),
            GridCoord::from_mm(2.0),
        );
        assert!(outer.contains_bbox(&inner));
        assert!(!inner.contains_bbox(&outer));
    }
}
