//! Model & geometry.

mod arrange;
mod deformers;
mod feathers;
mod hair;
mod labs_analysis;
mod labs_cutting;
mod labs_procedural;
mod labs_shapes;
mod labs_trees;
mod labs_uv;
mod labs_vision;
mod labs_worldbuilding;
mod polygons;
mod shapes;
mod surfaces;
mod tetrahedra;
mod usd_geometry;
mod volumes;
mod volumes_advanced;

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
        volumes::tools(),
        volumes_advanced::tools(),
        feathers::tools(),
        hair::tools(),
        labs_shapes::tools(),
        labs_cutting::tools(),
        labs_analysis::tools(),
        labs_uv::tools(),
        labs_trees::tools(),
        labs_worldbuilding::tools(),
        labs_procedural::tools(),
        labs_vision::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
