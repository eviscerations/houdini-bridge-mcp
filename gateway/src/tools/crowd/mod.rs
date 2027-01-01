//! Crowds and agents.

mod agent_motion;
mod agent_queries;
mod agents;
mod motion_paths;
mod simulation;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        agents::tools(),
        agent_motion::tools(),
        agent_queries::tools(),
        simulation::tools(),
        motion_paths::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
