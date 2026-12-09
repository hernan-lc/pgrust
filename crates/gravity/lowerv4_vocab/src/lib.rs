//! Pure graph vocabulary extracted from `gravity_lowerv4`: the graph free
//! functions and `EndKind` (graph), pipeline-end helpers (ends), and the
//! fold-order rules (fold). `gravity_lowerv4` re-exports these at their
//! original paths (`crate::graph::`*, `crate::effects::fold::`*,
//! `crate::frame::iface::`*); Gx itself stays in `gravity_lowerv4` because
//! its methods call back into ops/props/rerun/pipes.

pub mod ends;
pub mod fold;
pub mod graph;
pub mod overlay;
pub mod pipes;

pub use overlay::Overlay;
