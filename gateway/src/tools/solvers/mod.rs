//! Solvers & simulation.

mod characters;
mod common;
mod constraints;
mod fluids;
mod labs_effects;
mod mpm;
mod oceans_and_clouds;
mod particles;
mod pyro;
mod rbd;
mod vellum;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        rbd::tools(),
        fluids::tools(),
        particles::tools(),
        pyro::tools(),
        vellum::tools(),
        mpm::tools(),
        common::tools(),
        constraints::tools(),
        characters::tools(),
        oceans_and_clouds::tools(),
        labs_effects::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
