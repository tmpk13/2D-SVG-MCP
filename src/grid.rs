use pyo3::prelude::*;
use std::fmt;
use std::ops::{Add, Neg, Sub};

/// A coordinate snapped to the 0.25mm grid.
/// Internally stored as i64 representing multiples of 0.25mm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridCoord {
    ticks: i64,
}

impl GridCoord {
    pub const TICK_MM: f64 = 0.25;

    pub fn from_mm(mm: f64) -> Self {
        let ticks = (mm / Self::TICK_MM).round() as i64;
        Self { ticks }
    }

    pub fn from_ticks(ticks: i64) -> Self {
        Self { ticks }
    }

    pub fn to_mm(self) -> f64 {
        self.ticks as f64 * Self::TICK_MM
    }

    pub fn ticks(self) -> i64 {
        self.ticks
    }

    pub fn zero() -> Self {
        Self { ticks: 0 }
    }

    pub fn min(self, other: Self) -> Self {
        Self {
            ticks: self.ticks.min(other.ticks),
        }
    }

    pub fn max(self, other: Self) -> Self {
        Self {
            ticks: self.ticks.max(other.ticks),
        }
    }
}

impl Add for GridCoord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            ticks: self.ticks + rhs.ticks,
        }
    }
}

impl Sub for GridCoord {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            ticks: self.ticks - rhs.ticks,
        }
    }
}

impl Neg for GridCoord {
    type Output = Self;
    fn neg(self) -> Self {
        Self { ticks: -self.ticks }
    }
}

impl fmt::Display for GridCoord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}mm", self.to_mm())
    }
}

/// A point on the 0.25mm grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPoint {
    pub x: GridCoord,
    pub y: GridCoord,
}

impl GridPoint {
    pub fn new(x: GridCoord, y: GridCoord) -> Self {
        Self { x, y }
    }

    pub fn from_mm(x: f64, y: f64) -> Self {
        Self {
            x: GridCoord::from_mm(x),
            y: GridCoord::from_mm(y),
        }
    }

    pub fn origin() -> Self {
        Self {
            x: GridCoord::zero(),
            y: GridCoord::zero(),
        }
    }

    pub fn translate(self, dx: GridCoord, dy: GridCoord) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}

impl Add for GridPoint {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for GridPoint {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl fmt::Display for GridPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// -- PyO3 wrappers --

#[pyclass(name = "GridCoord", frozen)]
#[derive(Clone)]
pub struct PyGridCoord {
    pub inner: GridCoord,
}

#[pymethods]
impl PyGridCoord {
    #[staticmethod]
    fn from_mm(mm: f64) -> Self {
        Self {
            inner: GridCoord::from_mm(mm),
        }
    }

    #[staticmethod]
    fn from_ticks(ticks: i64) -> Self {
        Self {
            inner: GridCoord::from_ticks(ticks),
        }
    }

    #[getter]
    fn mm(&self) -> f64 {
        self.inner.to_mm()
    }

    #[getter]
    fn ticks(&self) -> i64 {
        self.inner.ticks()
    }

    fn __repr__(&self) -> String {
        format!("GridCoord({})", self.inner)
    }
}

#[pyclass(name = "GridPoint", frozen)]
#[derive(Clone)]
pub struct PyGridPoint {
    pub inner: GridPoint,
}

#[pymethods]
impl PyGridPoint {
    #[new]
    fn new(x_mm: f64, y_mm: f64) -> Self {
        Self {
            inner: GridPoint::from_mm(x_mm, y_mm),
        }
    }

    #[getter]
    fn x_mm(&self) -> f64 {
        self.inner.x.to_mm()
    }

    #[getter]
    fn y_mm(&self) -> f64 {
        self.inner.y.to_mm()
    }

    fn __repr__(&self) -> String {
        format!("GridPoint({})", self.inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_coord_from_mm() {
        let c = GridCoord::from_mm(1.0);
        assert_eq!(c.ticks(), 4);
        assert_eq!(c.to_mm(), 1.0);
    }

    #[test]
    fn test_grid_coord_snapping() {
        // 0.3mm should snap to 0.25mm (1 tick)
        let c = GridCoord::from_mm(0.3);
        assert_eq!(c.ticks(), 1);
        assert_eq!(c.to_mm(), 0.25);

        // 0.4mm should snap to 0.5mm (2 ticks)
        let c = GridCoord::from_mm(0.4);
        assert_eq!(c.ticks(), 2);
        assert_eq!(c.to_mm(), 0.5);
    }

    #[test]
    fn test_grid_coord_arithmetic() {
        let a = GridCoord::from_mm(1.0);
        let b = GridCoord::from_mm(2.5);
        assert_eq!((a + b).to_mm(), 3.5);
        assert_eq!((b - a).to_mm(), 1.5);
        assert_eq!((-a).to_mm(), -1.0);
    }

    #[test]
    fn test_grid_point_translate() {
        let p = GridPoint::from_mm(1.0, 2.0);
        let moved = p.translate(GridCoord::from_mm(3.0), GridCoord::from_mm(-1.0));
        assert_eq!(moved.x.to_mm(), 4.0);
        assert_eq!(moved.y.to_mm(), 1.0);
    }
}
