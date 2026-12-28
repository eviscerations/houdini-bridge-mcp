//! Machine learning and ONNX inference.
//!
//! Python side: `handlers/ml.py`, `handlers/ml_dataprep_w13.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- ML / ONNX inference lane (data-only: one confined modelfile, NO code/custom-op param) ----
        ToolDef {
            name: "onnx_inference",
            category: "ML / ONNX inference",
            description: "Run a confined ONNX tensor-graph model over point attributes or a volume field — learned super-res / denoise / segmentation of clouds & volumes. Bounded graph only: NO custom ops, NO code. modelfile is workdir-confined (from the trusted downloader). The node is configured but NOT cooked here (a malformed model can crash on load); it resolves on downstream cook with a hash-pinned file.",
            params: vec![
                Param::req("input", NodePath, "Upstream SOP (geometry/volume to feed the model)."),
                Param::req("modelfile", FsPath { write: false }, "Confined .onnx path (from the model downloader allowlist)."),
                Param::req("input_name", Str, "Model input tensor name."),
                Param::req("input_type", Enum(&["point", "volume", "detail", "prim"]), "Where to read the input from."),
                Param::opt("input_data", Str, "Houdini attribute/field name to bind to the input tensor."),
                Param::opt("output_name", Str, "Model output tensor name."),
                Param::opt("output_type", Enum(&["point", "volume", "detail"]), "Where to write the output."),
                Param::opt("output_data", Str, "Attribute/field name to write the output into."),
                Param::opt("max_batch", Int { min: 1, max: 4096 }, "Optional max batch size."),
                Param::opt("keep_input", Bool, "Keep the original input geometry alongside the result."),
                Param::opt("setup_shapes", Bool, "Opt-in ONLY for a trusted model: introspect the graph to auto-fill tensor shapes (would crash on a malformed file)."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_regression",
            category: "ML / ONNX inference",
            description: "Train-inline + infer an attribute regression from a Labeled-Examples input — learned mask/label/value prediction on point clouds & heightfields. NO model file, NO acquisition surface: the safest ML tool.",
            params: vec![
                Param::req("input", NodePath, "Input Component SOP (data to predict on)."),
                Param::req("examples", NodePath, "Labeled Examples SOP (auto-bridged if in another network)."),
                Param::req("method", Enum(&["linear", "kernel", "proximity"]), "Regression method."),
                Param::opt("kernel", Enum(&["gaussian", "polynomial", "sigmoid"]), "Kernel (method=kernel)."),
                Param::opt("width", Num { min: 0.0001, max: 1_000_000.0 }, "Gaussian kernel width."),
                Param::opt("weight_decay", Num { min: 0.0, max: 1_000_000.0 }, "Regularization (linear/kernel)."),
                Param::opt("input_attribute", Str, "Point attribute read as the input feature."),
                Param::opt("output_attribute", Str, "Point attribute written with the prediction."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "pca",
            category: "ML / ONNX inference",
            description: "Principal Component Analysis over point/volume attributes — feature compression, shape-space analysis, and the preprocessing front end to ml_regression. No model file.",
            params: vec![
                Param::req("input", NodePath, "Input SOP (data to analyse/project)."),
                Param::opt("basis", NodePath, "Analysis-result SOP wired to input 1 (for project/reconstruct; auto-bridged)."),
                Param::opt("datatype", Enum(&["point", "volume"]), "Operate on point attributes or a volume."),
                Param::opt("mode", Enum(&["analyse", "scree", "project", "reconstruct"]), "PCA mode."),
                Param::opt("attribs", Str, "Attribute name(s) to analyse."),
                Param::opt("components", Int { min: 1, max: 4096 }, "Number of principal components."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_volume_upres",
            category: "ML / ONNX inference",
            description: "Learned volumetric super-resolution — sim coarse, upres detail (pyro/fluid content lane). modelfile is a confined .onnx; configured but NOT cooked here (resolves on downstream cook with a hash-pinned file).",
            params: vec![
                Param::req("input", NodePath, "Upstream SOP carrying the volume to upres."),
                Param::req("modelfile", FsPath { write: false }, "Confined .onnx path (from the model downloader allowlist)."),
                Param::opt("volume", Str, "Volume field name to upres."),
                Param::opt("scale", Num { min: 1.0, max: 10.0 }, "Upres scale factor (float; node range 1..10)."),
                Param::opt("tile_size", Int { min: 1, max: 1024 }, "Tile size for tiled inference."),
                Param::opt("padding", Int { min: 0, max: 256 }, "Tile padding."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },

        // ---- native ----
        ToolDef {
            name: "acquire_model",
            category: "ML / ONNX inference",
            description: "Download an ONNX model for the ML tools from the HuggingFace host allowlist into <workdir>/models/, verified against a pinned sha256. Guarded egress only (https, allowlisted hosts re-checked across redirects, size-capped, atomic write); NO arbitrary-URL path — you pass a repo id + filename + sha256, never a URL. A hash mismatch deletes the file and fails. The resulting path feeds onnx_inference / ml_volume_upres modelfile.",
            params: vec![
                Param::req("repo", Str, "HuggingFace repo id, 'org/model'."),
                Param::req("file", Str, "Repo-relative model filename (e.g. model.onnx)."),
                Param::req("sha256", Str, "Pinned sha256 hex digest (integrity is required)."),
                Param::opt("revision", Str, "Git revision/branch/tag (default 'main')."),
                Param::opt("max_bytes", Int { min: 1, max: 8_000_000_000 }, "Download size cap in bytes."),
            ],
        },

        // ---- handlers/ml_dataprep_w13.py ----
        ToolDef {
            name: "ml_example",
            category: "ML / ONNX inference",
            description: "Pair an Input Component (input 0) with a Target Component (input 1, required) into one supervised training EXAMPLE (ml_example) — the atom of an ML dataset (features -> targets). Feed the result to ml_example_partition / ml_extract_example or the shipped export_ml_example_* writers.",
            params: vec![
                Param::req("input", NodePath, "Input Component SOP (features) — input 0."),
                Param::req("target", NodePath, "Target Component SOP (labels/targets) — input 1 (auto-bridged)."),
                Param::opt("use_packed_input", Bool, "Treat the input side as a packed component."),
                Param::opt("use_packed_target", Bool, "Treat the target side as a packed component."),
                Param::opt("input_validity_attrib", Str, "Per-point validity-mask attribute for the input."),
                Param::opt("target_validity_attrib", Str, "Per-point validity-mask attribute for the target."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_extract_example",
            category: "ML / ONNX inference",
            description: "Pull a single training example (by index) back out of an Examples stream (ml_extractexample) — inspect/preview one sample. Input 0 = an Examples stream (e.g. from ml_example).",
            params: vec![
                Param::req("input", NodePath, "Examples stream SOP — input 0."),
                Param::opt("index", Int { min: 0, max: 100_000_000 }, "Which example to extract."),
                Param::opt("keep_packed", Bool, "Keep the extracted component packed (else unpack to native geo)."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_attrib_generate",
            category: "ML / ONNX inference",
            description: "Synthesise randomised attribute values on a prototype (ml_attribgenerate) — data-augment a training set with controlled random inputs. Input 0 = the Prototype geometry. distribution is a bounded distribution-name TOKEN (uniform/gaussian/normal/poisson/...), NOT a code/expression surface.",
            params: vec![
                Param::req("input", NodePath, "Prototype geometry SOP — input 0."),
                Param::opt("random_seed", Int { min: 0, max: 1_000_000_000 }, "Random seed for the augmentation."),
                Param::opt("sample_count", Int { min: 1, max: 1_000_000 }, "How many samples to generate."),
                Param::opt("point_attribute", Str, "Point attribute to write (first contribution)."),
                Param::opt("tuple_size", Int { min: 1, max: 256 }, "Component count of the generated attribute."),
                Param::opt("distribution", Str, "Distribution token: uniform | gaussian | normal | poisson | ..."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_pose_generate",
            category: "ML / ONNX inference",
            description: "Sample randomised skeleton poses from a Pose Prototype (ml_posegenerate) — the training-data generator for pose-space / ML deformers. Input 0 = a KineFX skeleton (Pose Prototype). Pure generator: no model file, no training.",
            params: vec![
                Param::req("input", NodePath, "Pose Prototype (KineFX skeleton) SOP — input 0."),
                Param::opt("random_seed", Int { min: 0, max: 1_000_000_000 }, "Seed for pose sampling."),
                Param::opt("sample_count", Int { min: 1, max: 1_000_000 }, "How many poses to generate."),
                Param::opt("joint_group", Str, "Restrict which joints are varied."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_pose_serialize",
            category: "ML / ONNX inference",
            description: "Flatten a skeleton pose into a serial point ATTRIBUTE (ml_poseserialize) — turn a rig pose into the fixed-length feature vector an ML model consumes. Input 0 = the Pose (KineFX skeleton). NO file param (writes an attribute, not a file).",
            params: vec![
                Param::req("input", NodePath, "Pose (KineFX skeleton) SOP — input 0."),
                Param::opt("joint_group", Str, "Restrict which joints are serialized."),
                Param::opt("serial_attribute", Str, "Name of the output serial attribute."),
                Param::opt("mode", Enum(&["subskeleton", "alllocal"]), "Serialization scheme."),
                Param::opt("include_world_rotation", Bool, "subskeleton: add the root world rotation."),
                Param::opt("include_rotation", Bool, "alllocal: include local rotation channels."),
                Param::opt("local_rotation_group", Str, "alllocal: joints whose local rotation is written."),
                Param::opt("include_translation", Bool, "alllocal: include local translation channels."),
                Param::opt("local_translation_group", Str, "alllocal: joints whose local translation is written."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_example_partition",
            category: "ML / ONNX inference",
            description: "Split an Examples stream into parts no larger than max_part_size (ml_examplepartition) — batch a large training set into manageable chunks. Input 0 = an Examples stream.",
            params: vec![
                Param::req("input", NodePath, "Examples stream SOP — input 0."),
                Param::opt("max_part_size", Int { min: 1, max: 100_000_000 }, "Max examples per part."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
        ToolDef {
            name: "ml_deform",
            category: "ML / ONNX inference",
            description: "WIRE-ONLY: build the learned character deformer (ml_deform) — apply a TRAINED model to deform a skin, driven by a skeleton pose. Configured but NOT cooked here (a malformed model can crash Houdini on load — same posture as onnx_inference); the USER fires the deform with a hash-pinned model. Inputs: Skin to Deform (0), Capture Pose (1), Animated Pose (2), Residual Blend Shapes (3, opt). modelfile is workdir-confined. The reload button is never pressed.",
            params: vec![
                Param::req("input", NodePath, "Skin to Deform SOP — input 0."),
                Param::req("modelfile", FsPath { write: false }, "Confined trained-model path (from the model downloader allowlist)."),
                Param::opt("capture_pose", NodePath, "Capture Pose (rest skeleton) — input 1 (auto-bridged)."),
                Param::opt("animated_pose", NodePath, "Animated Pose (driving skeleton) — input 2 (auto-bridged)."),
                Param::opt("residual_blend_shapes", NodePath, "Residual Blend Shapes — input 3 (auto-bridged)."),
                Param::opt("joint_group", Str, "Restrict the driving joints."),
                Param::opt("enforce_joint_limits", Bool, "Clamp the pose to the joint limits."),
                Param::opt("joint_limits", Str, "Joint-limits specification string."),
                Param::opt("name", Str, "Optional node name."),
            ],
        },
    ]
}
