use pyo3::prelude::*;

mod bbox;
mod board;
mod component;
mod constraint;
mod error;
mod grid;
mod overlap;
mod placement;
mod solver;

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<grid::PyGridCoord>()?;
    m.add_class::<grid::PyGridPoint>()?;
    m.add_class::<component::PyFeature>()?;
    m.add_class::<component::PyComponentDef>()?;
    m.add_class::<placement::PyPlacedComponent>()?;
    m.add_class::<board::PyBoard>()?;
    m.add_class::<constraint::Side>()?;
    m.add_class::<constraint::Rotation>()?;
    m.add_class::<constraint::Alignment>()?;
    Ok(())
}
