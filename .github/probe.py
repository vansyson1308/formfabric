import base64, gzip, json, os, sys, time
from concurrent.futures import ProcessPoolExecutor
CASES = {"sample_tshirt": "tshirt", "top1": {"kind": "top", "weld": 1}, "top3": {"kind": "top"}, "ao_dai1": {"kind": "ao_dai", "weld": 1}, "trousers3": {"kind": "trousers"}, "skirt3": {"kind": "skirt"}}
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
    os.environ["FFB_DUMP"] = f"/tmp/{name}.txt"
    try:
        s = ffb_engine.Engine()
        m = call(s, "sample.load", name=d) if isinstance(d, str) else call(s, "design.make", design=d, lang="vi")
        call(s, "sim.reset")
        path = f"/tmp/{name}.txt"
        return name, {"title": m["title"], "seams": {}, "panels": {}, "seconds": 0}, {path: base64.b64encode(gzip.compress(open(path, "rb").read(), 9)).decode()}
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
