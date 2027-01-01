"""Typed arguments must reach the node they name. Every case here is an argument the handler once
accepted and then lost (wrong parm, wrong menu token, input ignored), found while building a full
scene through the bridge. Real dispatch path, real cooks, readback from the cooked result.
Also locks the two shorter answers: what a USD call reports, and the envelope. Exit 1 on ANY failure."""
import sys
import hou
import houdini_executor.server as srv
import houdini_executor.handlers  # noqa: F401
from houdini_executor import governor
from houdini_executor.handlers._parmutil import STAGE_PRIMS_MAX

R = srv._REGISTRY
OK, FAIL = [], []


def call(tool, **params):
    return R[tool]["fn"](params)


def check(cond, msg):
    (OK if cond else FAIL).append(msg)
    print(("ok   " if cond else "FAIL ") + msg)


def case(fn):
    try:
        fn()
    except Exception as ex:  # noqa: BLE001
        check(False, "%s raised: %r" % (fn.__name__, ex))


def box(path):
    return hou.node(path).geometry().boundingBox()


def land(name):
    """A small flat heightfield in its own /obj geo."""
    geo = hou.node("/obj").createNode("geo", name)
    hf = geo.createNode("heightfield")
    hf.parmTuple("size").set((40, 40))
    hf.setDisplayFlag(True)
    return geo


def near(a, b, tol=0.02):
    return abs(a - b) <= tol


# ── modelling ────────────────────────────────────────────────────────────────────────────────────
@case
def primitive_sizes():
    b = box(call("create_primitive", name="g", type="grid", size=[30, 12, 0])["sop"]).sizevec()
    check(sorted(round(v, 3) for v in b) == [0, 12, 30], "grid takes `size` (%s)" % (tuple(b),))
    t = call("create_primitive", name="t", type="tube", radius=1, height=2, cols=24)
    check(hou.node(t["sop"]).evalParm("cols") == 24, "tube takes `cols`")


@case
def color_class():
    src = call("create_primitive", name="c", type="box", size=[1, 1, 1])["sop"]
    for cls, find in (("point", "findPointAttrib"), ("prim", "findPrimAttrib"),
                      ("vertex", "findVertexAttrib"), ("detail", "findGlobalAttrib")):
        g = hou.node(call("set_color", input=src, color=[1, 0, 0], **{"class": cls})["node"]).geometry()
        check(getattr(g, find)("Cd") is not None, "set_color class=%s writes a %s attribute" % (cls, cls))


@case
def drape_direction():
    floor = call("create_primitive", name="floor", type="grid", size=[100, 100, 0])["sop"]
    ball = call("create_primitive", name="ball", type="sphere", radius=1)["sop"]
    ball = call("transform", input=ball, ty=10)["node"]
    b = box(call("drape", input=ball, collision=floor)["node"])
    check(near(b.minvec()[1], 0) and near(b.maxvec()[1], 0), "drape falls straight down onto the surface")
    b = box(call("drape", input=ball, collision=floor, distance=5)["node"])
    check(b.minvec()[1] > 8, "drape `distance` is how far a point may travel")
    pointy = call("normals", input=ball, mode="point")["node"]
    n = hou.node(call("drape", input=pointy, collision=floor)["node"])
    moved = max(abs(p.position()[i] - q.position()[i]) for i in (0, 2)
                for p, q in zip(n.inputs()[0].geometry().points(), n.geometry().points()))
    check(n.inputs()[0].geometry().findPointAttrib("N") is not None and moved < 1e-3,
          "drape falls straight down when the points have normals of their own")


@case
def volume_from_another_object():
    geo = land("hv")
    pts = call("create_primitive", name="pv", type="grid", size=[10, 10, 0])["sop"]
    r = call("attribute_from_volume", input=pts, volume=geo.displayNode().path(), field="height",
             attrib_name="h", default_value=[7, 7, 7, 7])
    n = hou.node(r["node"])
    check(r["cooked"] and n.inputs()[1] is not None and n.geometry().findPointAttrib("h") is not None,
          "attribute_from_volume reads a volume in another object")


# ── terrain ──────────────────────────────────────────────────────────────────────────────────────
@case
def heightfield_branches():
    geo = land("hb")
    first = call("heightfield_noise", input=geo.path(), name="first")["node"]
    second = call("heightfield_blur", input=geo.path(), name="second")["node"]
    check(hou.node(second).inputs()[0].path() == first, "input = the geo: goes on the end of the chain")
    side = call("heightfield_maskbyfeature", input=first, name="side")["node"]
    check(hou.node(side).inputs()[0].path() == first, "input = an earlier node: starts there")
    check(hou.node(second).inputs()[0].path() == first, "and the chain it left is as it was")


# ── copernicus ───────────────────────────────────────────────────────────────────────────────────
@case
def cop_signatures():
    for kw, want in (({"mono": .1}, "Mono"), ({"color": [1, 2, 3]}, "RGB"), ({"rgba": [1, 2, 3, 4]}, "RGBA")):
        n = hou.node(call("cop_constant", **kw)["node"])
        check(str(n.outputDataTypes()[0]) == want, "cop_constant %s gives %s (%s)" % (list(kw)[0], want, n.outputDataTypes()))
    three = ",".join(call("cop_constant", mono=v)["node"] for v in (.1, .2, .3))
    n = hou.node(call("cop_channel_join", inputs=three)["node"])
    check(str(n.outputDataTypes()[0]) == "RGB", "cop_channel_join of three gives RGB (%s)" % (n.outputDataTypes(),))
    n = hou.node(call("cop_file", filename=srv.WORKING_DIR + "/none.png")["node"])
    check(n.evalParm("aovs") >= 1, "cop_file has a picture output")


# ── solaris ──────────────────────────────────────────────────────────────────────────────────────
@case
def karma_and_lights():
    n = hou.node(call("karma_render_settings", pathtraced_samples=32)["node"])
    check(n.evalParm("convergence_mode") == "Path Traced", "pathtraced_samples turns on the mode that reads it")
    n = hou.node(call("usd_light_geometry", primpattern="/x", apischema="MeshLightAPI", intensity=7)["node"])
    check(near(n.evalParm("meshlightAPI_intensity"), 7), "mesh light intensity lands on the mesh light")


@case
def usd_answers_name_what_changed():
    a = call("usd_prim_cube", primpath="/set/a")
    b = call("usd_prim_cube", primpath="/set/b", input=a["node"])
    check(b["prims"] == ["/set/b"] and b["prim_count"] >= 3, "a second cube reports itself, not the stage (%s)" % b["prims"])
    m = call("usd_xform", input=b["node"], primpattern="/set/a", t=[1, 2, 3])
    check("/set/a" in m["prims"] and "/set/b" not in m["prims"], "usd_xform reports the prim it moved (%s)" % m["prims"])
    m = call("usd_xform", input=b["node"], primpattern="/nothing/here", t=[1, 2, 3])
    check(m.get("changed") is False and bool(m["prims"]), "a pattern that matches nothing says so")
    check(len(m["prims"]) <= STAGE_PRIMS_MAX, "the list has a limit")


# ── governor ─────────────────────────────────────────────────────────────────────────────────────
@case
def envelope_is_brief_when_ok():
    st = governor.envelope_status()
    got = governor._brief(st)
    want = 3 if st.get("band") == "ok" and "vram_avail_gb" in st else len(st)
    check(len(got) <= want and got.get("band") == st.get("band"), "envelope answer, band %s: %s" % (st.get("band"), sorted(got)))


print("\n==== %d ok / %d FAIL ====" % (len(OK), len(FAIL)))
sys.exit(1 if FAIL else 0)
