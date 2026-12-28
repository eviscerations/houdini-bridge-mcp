//! Groups & attributes.

mod attribute_adjust;
mod attributes;
mod groups;
mod labs_attributes;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        groups::tools(),
        attributes::tools(),
        attribute_adjust::tools(),
        labs_attributes::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
