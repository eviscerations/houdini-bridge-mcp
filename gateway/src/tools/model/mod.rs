//! Model & geometry.

mod arrange;
mod deformers;
mod feathers;
mod hair;
mod polygons;
mod shapes;
mod surfaces;
mod tetrahedra;
mod usd_geometry;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        polygons::tools(),
        shapes::tools(),
        arrange::tools(),
        surfaces::tools(),
        deformers::tools(),
        tetrahedra::tools(),
        usd_geometry::tools(),
        feathers::tools(),
        hair::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
