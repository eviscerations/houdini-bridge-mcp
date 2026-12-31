"""Cloud-CI-safe test of the terrain downloader: no network, no Houdini.

Needs only what downloader/requirements.txt installs, so it also proves that list is complete.
Run: `python tests/executor/test_terrain_cloud.py` (exit 0 = pass)."""
import importlib.util
import os
import sys
import tempfile

if importlib.util.find_spec("hou") and not importlib.util.find_spec("rasterio"):
    print("terrain downloader test SKIPPED under hython: it needs rasterio, which Houdini does not include. "
          "The downloader runs in its own Python; CI runs this test there.")
    sys.exit(0)

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
from downloader import acquire, montana_lidar, usgs_1m  # noqa: E402

FAIL = []


def chk(label, cond):
    print(("  OK  " if cond else " FAIL ") + label)
    if not cond:
        FAIL.append(label)


# --- Montana quads: every sheet the box touches -------------------------------------------------------
corner = acquire.bbox_from_point(46.875, -114.0, 500)
chk("a box over a sheet corner needs all 4 sheets",
    montana_lidar.quads_for_bbox(*corner) == ["46113g8", "46113h8", "46114g1", "46114h1"])
chk("a box inside one sheet needs 1",
    montana_lidar.quads_for_bbox(*acquire.bbox_from_point(46.8125, -113.9375, 500)) == ["46113g8"])
chk("a box that is exactly one sheet needs 1",
    montana_lidar.quads_for_bbox(-114.0, 46.75, -113.875, 46.875) == ["46113g8"])


# --- several surveys publish the same 1 m tile: take the full one, not a nearly empty one --------------
def item(project, size):
    return {"url": f"https://example.invalid/USGS_1M_11_x57y533_{project}.tif", "size": size}


dest = tempfile.mkdtemp(prefix="hmcp_ci_terrain_")
open(os.path.join(dest, "USGS_1M_11_x57y533_edge.tif"), "w").close()  # left over from an earlier fetch
real = usgs_1m.query, usgs_1m.fetch
usgs_1m.query = lambda bbox, max_results=50: [item("edge", 7), item("full", 287), item("unknown", None)]
usgs_1m.fetch = lambda it, dest, on_progress=None: os.path.join(dest, it["url"].rsplit("/", 1)[-1])
try:
    got = acquire.fetch_1m_tiles((0, 0, 1, 1), dest)
    chk("takes the full survey, even with the small one already on disk",
        [os.path.basename(p) for p in got] == ["USGS_1M_11_x57y533_full.tif"])
    open(got[0], "w").close()
    usgs_1m.fetch = None  # a second download would now fail
    chk("does not download the same file twice", acquire.fetch_1m_tiles((0, 0, 1, 1), dest) == got)
finally:
    usgs_1m.query, usgs_1m.fetch = real


# --- 1 m tiles that are empty where it matters --------------------------------------------------------
def write_tif(path, west_filled):
    """A 1 degree tile (47N 114W corner) at 500 m elevation, with only its west part filled."""
    import rasterio
    from rasterio.transform import from_origin
    a = np.full((200, 200), -999999.0, dtype="float32")
    a[:, : int(200 * west_filled)] = 500.0
    with rasterio.open(path, "w", driver="GTiff", width=200, height=200, count=1, dtype="float32",
                       crs="EPSG:4269", transform=from_origin(-114, 47, 1 / 200, 1 / 200),
                       nodata=-999999.0) as dst:
        dst.write(a, 1)
    return path


# --- one Montana sheet with two surveys: use the one that covers the place ------------------------------
def quad_product(quad, project, product, west_filled):
    folder = os.path.join(quad, project, product)
    os.makedirs(folder)
    return write_tif(os.path.join(folder, f"46113g8_{product}.tif"), west_filled)


dest = tempfile.mkdtemp(prefix="hmcp_ci_terrain_")
quad = os.path.join(dest, "46113g8")
for survey, filled in (("A_EDGE", 0.05), ("B_FULL", 1.0)):
    quad_product(quad, survey, "HFDEM", filled)
    quad_product(quad, survey, "Hillshade", filled)
real_quads, real_quad = montana_lidar.quads_for_bbox, montana_lidar.fetch_quad
montana_lidar.quads_for_bbox = lambda *bbox: ["46113g8"]
montana_lidar.fetch_quad = lambda q, dest, on_progress=None: quad
try:
    res = acquire.run(dest, (-113.6, 46.4, -113.4, 46.6), source="mt_lidar")
finally:
    montana_lidar.quads_for_bbox, montana_lidar.fetch_quad = real_quads, real_quad
chk("two surveys in a sheet: the one that covers the place", float(np.median(np.load(res["tiles"][0]))) == 500.0
    and "note" not in res)
chk("the hillshade comes from the same survey", [t.split(os.sep)[-3] for t in res["textures"]] == ["B_FULL"])


def run_with(west_filled, bbox):
    """acquire.run with the network replaced by local tiles; the 10 m tile is always full."""
    dest = tempfile.mkdtemp(prefix="hmcp_ci_terrain_")
    asked = []

    def fake_fetch(source, bbox, dest, product="13", **_):
        asked.append(source)
        return [write_tif(os.path.join(dest, f"{source}.tif"), west_filled if source == "1m" else 1.0)]

    real, acquire.fetch_tiles = acquire.fetch_tiles, fake_fetch
    try:
        return acquire.run(dest, bbox, scale="large"), asked
    finally:
        acquire.fetch_tiles = real


BOX = (-113.6, 46.4, -113.4, 46.6)  # the middle of the tile

res, asked = run_with(1.0, BOX)
chk("full 1 m data: kept, no note", res["source"] == "1m" and "note" not in res and asked == ["1m"])
res, asked = run_with(0.5, BOX)
chk("half 1 m data: kept, with a note", res["source"] == "1m" and "50%" in res.get("note", ""))
res, asked = run_with(0.05, BOX)
chk("no 1 m data here: 10 m used instead, with a note",
    res["source"] == "3dep" and asked == ["1m", "3dep"] and "10 m" in res.get("note", ""))
chk("the tile handed back holds real ground", float(np.load(res["tiles"][0]).max()) == 500.0)

print("FAILED: " + ", ".join(FAIL) if FAIL else "all terrain downloader checks passed")
sys.exit(1 if FAIL else 0)
