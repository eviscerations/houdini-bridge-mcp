//! What each tool does to the user's scene and files, as the MCP tool annotations a client reads from
//! `tools/list`. A client can use them to run the read-only tools freely and to ask before the ones that
//! delete or overwrite. They are hints for the client and change nothing about how a call is checked here.
//!
//! A tool in neither list adds nodes, or changes only what the viewport and panels show. The wire-only
//! exporters and render nodes belong there too, because the bridge never fires them.

use serde_json::{json, Value};

/// Tools that only report. They create no node, set no value and write no file.
const READ_ONLY: &[&str] = &[
    "capabilities",
    "find_error_nodes",
    "get_parm",
    "hotkey_reference",
    "list_keyframes",
    "list_node_types",
    "list_working_dir",
    "mem",
    "node_reference",
    "read_geo_stats",
    "read_network",
    "recipe_reference",
    "scene_info",
    "ui_reference",
    "vex_reference",
];

/// Tools that can delete something, replace a value, or write over a file in the working directory.
const DESTRUCTIVE: &[&str] = &[
    "batch", // can hold any other tool
    "batch_export",
    "camera_aim",
    "clear_scene",
    "define_hda",
    "delete_keyframes",
    "delete_node",
    "export_alembic",
    "export_cache",
    "export_fbx",
    "export_geometry",
    "export_gltf",
    "export_pointcloud",
    "export_usd",
    "flipbook",
    "isolate",
    "mesh_pointcloud",
    "save_scene",
    "save_view_to_camera",
    "set_keyframe",
    "set_node_flags", // unlocking a locked node drops its stored geometry
    "set_parm",
    "shader_connect",
    "shader_set_param",
    "usd_export_sop",
];

/// Tools that go out to the network (public terrain and model sources).
const OPEN_WORLD: &[&str] = &["acquire_model", "acquire_terrain"];

/// The `annotations` object for one tool in `tools/list`.
pub fn annotations(name: &str) -> Value {
    let read_only = READ_ONLY.contains(&name);
    let open_world = OPEN_WORLD.contains(&name);
    if read_only {
        // `destructiveHint` only has a meaning for tools that are not read-only.
        json!({ "readOnlyHint": true, "openWorldHint": open_world })
    } else {
        json!({
            "readOnlyHint": false,
            "destructiveHint": DESTRUCTIVE.contains(&name),
            "openWorldHint": open_world
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::THROTTLED_TOOLS;
    use crate::tools::mvp_catalog;

    #[test]
    fn every_label_names_a_real_tool() {
        let catalog = mvp_catalog();
        for name in READ_ONLY.iter().chain(DESTRUCTIVE).chain(OPEN_WORLD) {
            assert!(catalog.iter().any(|t| t.name == *name), "{name} is labelled but not in the catalog");
        }
    }

    #[test]
    fn labels_do_not_contradict_each_other() {
        for name in READ_ONLY {
            assert!(!DESTRUCTIVE.contains(name), "{name} is labelled both read-only and destructive");
        }
        for name in THROTTLED_TOOLS {
            assert!(DESTRUCTIVE.contains(name), "{name} is throttled as destructive but not labelled so");
        }
    }

    #[test]
    fn every_listed_tool_carries_its_labels() {
        for t in mvp_catalog() {
            let a = &t.listing()["annotations"];
            assert!(a["readOnlyHint"].is_boolean(), "{} has no readOnlyHint", t.name);
            assert!(a["openWorldHint"].is_boolean(), "{} has no openWorldHint", t.name);
            assert_eq!(a["destructiveHint"].is_boolean(), a["readOnlyHint"] == false, "{}", t.name);
        }
        assert_eq!(annotations("scene_info")["readOnlyHint"], true);
        assert_eq!(annotations("delete_node")["destructiveHint"], true);
        assert_eq!(annotations("create_primitive")["destructiveHint"], false);
        assert_eq!(annotations("acquire_terrain")["openWorldHint"], true);
    }
}
