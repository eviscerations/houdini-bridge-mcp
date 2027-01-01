//! Copernicus (COP): image work on the GPU.

mod basics;
mod color_and_light;
mod files_and_media;
mod filters;
mod geometry_and_vdb;
mod mattes_grunge_cables;
mod noise_and_relief;
mod pyro;
mod texturing;
mod utilities;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        basics::tools(),
        filters::tools(),
        color_and_light::tools(),
        noise_and_relief::tools(),
        texturing::tools(),
        utilities::tools(),
        geometry_and_vdb::tools(),
        pyro::tools(),
        files_and_media::tools(),
        mattes_grunge_cables::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
