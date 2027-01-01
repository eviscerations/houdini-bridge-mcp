//! KineFX: characters, rigs and channels.

mod animation_rigs;
mod auto_rigs;
mod capture;
mod channel_editing;
mod channel_signals;
mod classic_tools;
mod constraints;
mod deform;
mod deform_rigs;
mod import_export;
mod mocap_rigs;
mod motion_clips;
mod rig;
mod skeleton;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        skeleton::tools(),
        rig::tools(),
        capture::tools(),
        deform::tools(),
        motion_clips::tools(),
        import_export::tools(),
        deform_rigs::tools(),
        classic_tools::tools(),
        animation_rigs::tools(),
        auto_rigs::tools(),
        mocap_rigs::tools(),
        constraints::tools(),
        channel_signals::tools(),
        channel_editing::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
