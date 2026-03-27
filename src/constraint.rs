use pyo3::prelude::*;

#[pyclass(frozen, eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

#[pyclass(frozen, eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rotation {
    R0,
    R90,
    R180,
    R270,
}

impl Rotation {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "R0" | "0" => Some(Self::R0),
            "R90" | "90" => Some(Self::R90),
            "R180" | "180" => Some(Self::R180),
            "R270" | "270" => Some(Self::R270),
            _ => None,
        }
    }

    /// Returns the rotation angle in degrees (clockwise).
    pub fn degrees(&self) -> f64 {
        match self {
            Self::R0 => 0.0,
            Self::R90 => 90.0,
            Self::R180 => 180.0,
            Self::R270 => 270.0,
        }
    }
}

#[pyclass(frozen, eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Alignment {
    Start,
    Center,
    End,
}

impl Alignment {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "start" => Some(Self::Start),
            "center" => Some(Self::Center),
            "end" => Some(Self::End),
            _ => None,
        }
    }
}

/// Internal constraint type (not exposed to Python directly).
pub enum PlacementConstraint {
    Absolute {
        position: crate::grid::GridPoint,
    },
    RelativeTo {
        anchor_id: String,
        side: Side,
        margin: crate::grid::GridCoord,
        alignment: Alignment,
    },
    FeatureAlign {
        self_feature: String,
        anchor_id: String,
        anchor_feature: String,
    },
}
