import base64, gzip, json, os, sys, time
from concurrent.futures import ProcessPoolExecutor
CASES = {
    "top": {"kind": "top"},
    "top_long": {"kind": "top", "sleeve": 100, "fit": 70, "neck": "v"},
    "top_bell": {"kind": "top", "sleeve": 90, "sleeve_flare": 90, "neck": "boat"},
    "dress": {"kind": "dress"},
    "dress_full": {"kind": "dress", "flare": 90, "sleeve": 30, "neck": "square"},
    "ao_dai": {"kind": "ao_dai"},
    "ao_dai_round": {"kind": "ao_dai", "neck": "round", "sleeve_flare": 60, "length": 50},
    "skirt": {"kind": "skirt"},
    "skirt_full": {"kind": "skirt", "flare": 100},
    "pencil": {"kind": "skirt", "flare": 0, "length": 50, "slit": 60},
    "trousers": {"kind": "trousers"},
    "palazzo": {"kind": "trousers", "flare": 90, "fit": 60},
}
def call(s, name, **a):
    r = json.loads(s.dispatch(name, json.dumps(a)))
    if not r["ok"]:
        raise RuntimeError(f"{name}: {r['error']}")
    return r["result"]
def one(item):
    import ffb_engine
    name, d = item
    t = time.time()
    try:
        s = ffb_engine.Session()
        m = call(s, "design.make", design=d, lang="vi")
        out = {"title": m["title"], "changes": [c["text"] for c in m["changes"]], "seams": {x["name"]: x["mismatch"] for x in m["seams"]}, "panels": {p["name"]: p["vertices"] for p in m["panels"]}}
        files = {}
        call(s, "sim.reset")
        for frames in (0, 60, 60):
            if frames:
                st = call(s, "sim.step", frames=frames)
                out[f"state{len(files)}"] = st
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
