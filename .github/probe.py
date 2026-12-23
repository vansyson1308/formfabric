import base64, gzip, json, os, sys, time
from concurrent.futures import ProcessPoolExecutor
CASES = {
    "sample_tshirt": "tshirt",
    "top_w0": {"kind": "top", "weld": 0},
    "top_w1": {"kind": "top", "weld": 1},
    "top": {"kind": "top"},
    "top_long_w1": {"kind": "top", "sleeve": 100, "fit": 70, "neck": "v", "weld": 1},
    "top_long": {"kind": "top", "sleeve": 100, "fit": 70, "neck": "v"},
    "top_bell": {"kind": "top", "sleeve": 90, "sleeve_flare": 90, "neck": "boat"},
    "ao_dai_w1": {"kind": "ao_dai", "weld": 1},
    "ao_dai": {"kind": "ao_dai"},
    "dress_full": {"kind": "dress", "flare": 90, "sleeve": 30, "neck": "square"},
    "skirt": {"kind": "skirt"},
    "trousers": {"kind": "trousers"},
}
def call(s, name_, **a):
    r = json.loads(s.dispatch(name_, json.dumps(a)))
    if not r["ok"]:
        raise RuntimeError(f"{name_}: {r['error']}")
    return r["result"]
def one(item):
    import ffb_engine
    name, d = item
    d = dict(d) if isinstance(d, dict) else d
    os.environ["FFB_WELD"] = str(d.pop("weld", 3)) if isinstance(d, dict) else "3"
    t = time.time()
    try:
        s = ffb_engine.Engine()
        m = call(s, "sample.load", name=d) if isinstance(d, str) else call(s, "design.make", design=d, lang="vi")
        out = {"title": m["title"], "changes": [c["text"] for c in m.get("changes", [])], "seams": {x["name"]: x["mismatch"] for x in m["seams"]}, "panels": {p["name"]: p["vertices"] for p in m["panels"]}}
        files = {}
        call(s, "sim.reset")
        run = []
        for frames in (0, 1, 39, 80):
            for n in [frames] if frames < 2 else [10] * (frames // 10):
                if n:
                    st = call(s, "sim.step", frames=n)
                    run.append([st["frame"], st["last"]["contacts"], round(st["last"]["max_velocity"]), round(st["kinetic_energy"]), st["seam_gap"]])
            out["run"] = run
            path = f"/tmp/{name}{len(files)}.obj"
            call(s, "export.run", format="obj", path=path)
            files[path] = base64.b64encode(gzip.compress(open(path, "rb").read(), 9)).decode()
        out["seconds"] = round(time.time() - t, 1)
        return name, out, files
    except Exception as e:
        return name, {"error": str(e)}, {}
if __name__ == "__main__":
    import ffb_engine
    c = json.loads(ffb_engine.catalogue())
    new = [x for x in c["commands"] if x["id"].startswith("design.")]
    print("CATALOGUE", json.dumps(new, ensure_ascii=False))
    print("ORDER", json.dumps([x["id"] for x in c["commands"]]))
    pick = os.environ.get("CASES", "").split(",") if os.environ.get("CASES") else list(CASES)
    with ProcessPoolExecutor(4) as ex:
        for name, out, files in ex.map(one, [(k, CASES[k]) for k in pick]):
            print("CASE", name, json.dumps(out, ensure_ascii=False))
            for p, b in files.items():
                for i in range(0, len(b), 30000):
                    print("FILE", os.path.basename(p), i // 30000, b[i:i + 30000])
            sys.stdout.flush()
