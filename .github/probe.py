import base64, gzip, json, os, sys, time
from concurrent.futures import ProcessPoolExecutor
CASES = {
    "sample_tshirt": "tshirt",
    "sample_dress": "dress",
    "sample_trousers": "trousers",
    "top": {"kind": "top"},
    "top_c": {"kind": "top", "circles": 1},
    "top_long_c": {"kind": "top", "sleeve": 100, "fit": 70, "neck": "v", "circles": 1},
    "ao_dai_c": {"kind": "ao_dai", "circles": 1},
    "dress_c": {"kind": "dress", "circles": 1},
    "dress_full_c": {"kind": "dress", "flare": 90, "sleeve": 30, "neck": "square", "circles": 1},
    "top_bare": {"kind": "top", "sleeve": 0},
    "top_loose": {"kind": "top", "fit": 80},
    "top_close": {"kind": "top", "fit": 20},
    "top_short": {"kind": "top", "length": 20},
    "top_long": {"kind": "top", "sleeve": 100, "fit": 70, "neck": "v"},
    "top_bell": {"kind": "top", "sleeve": 90, "sleeve_flare": 90, "neck": "boat"},
    "ao_dai": {"kind": "ao_dai"},
    "ao_dai_round": {"kind": "ao_dai", "neck": "round", "sleeve_flare": 60, "length": 50},
}
def call(s, name, **a):
    r = json.loads(s.dispatch(name, json.dumps(a)))
    if not r["ok"]:
        raise RuntimeError(f"{name}: {r['error']}")
    return r["result"]
def one(item):
    import ffb_engine
    name, d = item
    d = dict(d) if isinstance(d, dict) else d
    os.environ.pop("FFB_CIRCLES", None)
    if isinstance(d, dict) and d.pop("circles", 0):
        os.environ["FFB_CIRCLES"] = "1"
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
