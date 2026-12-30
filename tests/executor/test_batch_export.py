"""batch_export: one file per name, number or group, and a refusal for values it cannot use.

A value with a backtick or a `$` is refused before any node or file is made. The files go to a folder of their
own in the working directory, which is removed again."""
import os
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
import hou  # noqa: E402
from houdini_executor import server  # noqa: E402
from houdini_executor.handlers import deliver, vexwrangle  # noqa: E402

FAIL = []
BASE = os.path.realpath(server._effective_working_dir())  # noqa: SLF001
OUT = os.path.join(BASE, "hmcp_batch_export_%d" % os.getpid())
AUDIT = os.path.join(BASE, "vex_audit.log")
HAD_AUDIT = os.path.exists(AUDIT)
GEO = hou.node("/obj").createNode("geo", "hmcp_batch_export")


def chk(label, cond):
    print(("  OK  " if cond else " FAIL ") + label)
    if not cond:
        FAIL.append(label)


def pieces(values, attr="name", on_points=False):
    """A SOP with one triangle per value, and the value on the triangle or on its points."""
    geo = hou.Geometry()
    kind = hou.attribType.Point if on_points else hou.attribType.Prim
    geo.addAttrib(kind, attr, type(values[0])())
    for i, value in enumerate(values):
        prim = geo.createPolygon()
        for x, y in ((0, 0), (1, 0), (0, 1)):
            point = geo.createPoint()
            point.setPosition((x + 2 * i, y, 0))
            prim.addVertex(point)
            if on_points:
                point.setAttribValue(attr, value)
        if not on_points:
            prim.setAttribValue(attr, value)
    stash = GEO.createNode("stash")
    stash.parm("stash").set(geo)
    return stash


def nodes():
    return sorted(n.path() for n in hou.node("/").allSubChildren(recurse_in_locked_nodes=False))


def refused(label, node, bad, **params):
    before = nodes()
    try:
        deliver.batch_export(dict(params, input=node.path(), output_dir=OUT))
        err = ""
    except ValueError as exc:
        err = str(exc)
    chk("refuses %s" % label, err.startswith("REFUSED"))
    chk("  names the value and says to rename it", repr(bad) in err and "Rename" in err)
    chk("  leaves no node and no file", nodes() == before and not os.listdir(OUT))


def exported(label, node, want, **params):
    """Each piece has to hold its own single triangle."""
    result = deliver.batch_export(dict(params, input=node.path(), output_dir=OUT))
    chk("exports %s" % label, [f["partition"] for f in result["files"]] == want)
    counts = []
    for f in result["files"]:
        geo = hou.Geometry()
        geo.loadFromFile(f["output"])
        counts.append(len(geo.prims()))
        os.remove(f["output"])
    chk("  one triangle in each file %s" % counts, counts == [1] * len(want))


os.makedirs(OUT)
try:
    # The good value sorts first, so a check inside the export loop would already have written its file.
    for bad in ("`1+1`", "wood_`1+1`_x", "$HOME", "${HOME}", "wood_$F4", "50$"):
        refused("the name %r" % bad, pieces(["#1", bad]), bad)
    refused("a point attribute", pieces(["a", "`1+1`"], "part", True), "`1+1`", split_by="attribute", attribute="part")
    refused("a `$` in a point attribute", pieces(["a", "$OS"], "part", True), "$OS", split_by="attribute", attribute="part")

    # A value made inside the scene, not sent by the caller.
    vexwrangle._allow_attrib_expr = lambda: True  # noqa: SLF001
    for char, bad in ((96, "`1+1`"), (36, "$1+1$")):
        made = vexwrangle.set_attrib_expr({
            "target": pieces(["a", "b"]).path(), "run_over": "prims", "outputs": "name",
            "code": 's@name = sprintf("%%c1+1%%c", %d, %d);' % (char, char)})["node"]
        chk("set_attrib_expr made %r" % bad, hou.node(made).geometry().prims()[0].attribValue("name") == bad)
        refused("a value from set_attrib_expr", hou.node(made), bad)

    exported("names", pieces(["wall", "roof_01", "door-2.b"]), ["door-2.b", "roof_01", "wall"])
    exported("whole numbers", pieces([1, 2, 30], "id"), ["1", "2", "30"], split_by="attribute", attribute="id")
    exported("decimal numbers", pieces([0.5, 1.25], "w"), ["0.5", "1.25"], split_by="attribute", attribute="w")

    grouped = GEO.createNode("groupcreate")
    grouped.setInput(0, pieces(["a", "b"]))
    grouped.parm("groupname").set("first")
    grouped.parm("basegroup").set("0")
    exported("groups", grouped, ["first"], split_by="group")
finally:
    shutil.rmtree(OUT, ignore_errors=True)
    if not HAD_AUDIT and os.path.exists(AUDIT):
        os.remove(AUDIT)

print("RESULT: %s" % ("FAIL (%d): %s" % (len(FAIL), "; ".join(FAIL)) if FAIL else "PASS"))
sys.exit(1 if FAIL else 0)
