import math

import pytest

from app.services import engine

pytestmark = pytest.mark.skipif(not engine.available(), reason="the engine module is not built")


@pytest.fixture
def run(client):
    def call(command, /, **args):
        reply = client.post("/api/engine/dispatch", json={"name": command, "args": args}).json()
        assert reply["ok"], f"{command}: {reply}"
        return reply["result"]

    call("file.new")
    yield call
    call("file.new")


def panels(run):
    return {p["name"]: p for p in run("pattern.get")["panels"]}


def test_a_sentence_becomes_a_sewn_garment_and_undo_takes_it_back_in_one_step(run):
    wish = run("design.read", text="áo dài đỏ cổ thuyền tay loe", lang="vi")
    assert (wish["design"]["kind"], wish["design"]["neck"], wish["colour"]) == ("ao_dai", "boat", "#c62828")
    assert wish["wearable"] and wish["unheard"] == []
    run("body.load_default")
    made = run("design.make", design=wish["design"], colour=wish["colour"], lang="vi")
    assert set(panels(run)) == {"Thân sau", "Thân trước", "Tay áo phải", "Tay áo trái"}
    assert len(made["seams"]) == 10
    fabric = run("fabric.list")["fabrics"][0]
    assert [round(255 * c) for c in fabric["color"][:3]] == [0xC6, 0x28, 0x28]
    run("history.undo")
    assert panels(run) == {}
    run("history.redo")
    assert len(panels(run)) == 4


def test_a_design_made_shorter_gives_shorter_panels_on_the_same_body(run):
    run("body.load_default")
    height = {}
    for length in (30, 70):
        run("design.make", design={"kind": "dress", "length": length})
        height[length] = max(p[1] for p in ([q["p"] for q in panels(run)["Front"]["outline"]]))
    told = [run("design.preview", design={"kind": "dress", "length": n})["sizes"]["length"] for n in (30, 70)]
    assert height[70] - height[30] == pytest.approx(told[1] - told[0], abs=12)


def heights(run, made):
    """The lowest and the highest point of every panel, in millimetres above the floor."""
    out = {}
    for panel in made["panels"]:
        ys = [p[1] for p in run("sim.positions", panel=panel["id"], decimate=9)["positions"]]
        out[f"{panel['name']} {panel['id']}"] = (min(ys), max(ys))
    return out


def drape(run, made):
    run("sim.reset")
    was = heights(run, made)
    state = run("sim.step", frames=70)
    assert state["seam_gap"] < 4
    now = heights(run, made)
    low, high = min(y[0] for y in was.values()), max(y[1] for y in was.values())
    assert min(y[0] for y in now.values()) == pytest.approx(low, abs=60), f"from {was} to {now}"
    assert max(y[1] for y in now.values()) == pytest.approx(high, abs=60), f"from {was} to {now}"
    return state


KINDS = ["top", "shirt", "ba_ba", "hoodie", "jacket", "vest", "dress", "ao_dai", "jumpsuit", "skirt", "pleated_skirt", "tiered_skirt", "trousers", "joggers"]


def test_the_garments_on_offer(run):
    assert [k["id"] for k in run("design.options")["kinds"]] == KINDS


@pytest.mark.parametrize(
    "design",
    [{"kind": k} for k in KINDS] + [{"kind": "dress", "neck": "shirt"}, {"kind": "dress", "neck": "straps"}, {"kind": "jacket", "neck": "hood"}],
    ids=lambda d: "-".join(d.values()),
)
def test_every_kind_of_garment_hangs_where_it_was_drafted_with_its_seams_closed(run, design):
    drape(run, run("design.make", design=design))


def worn_triangles(run, panel):
    at = run("sim.positions", panel=panel)["positions"]
    return [[at[v] for v in t] for t in run("mesh.get", panel=panel)["triangles"]]


def depth_at(triangles, x, y):
    found = []
    for a, b, c in triangles:
        area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(area) < 1e-6:
            continue
        s = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area
        t = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area
        if min(s, t, 1 - s - t) >= -1e-6:
            found.append(a[2] + s * (b[2] - a[2]) + t * (c[2] - a[2]))
    return max(found, default=None)


@pytest.mark.parametrize("kind", ["shirt", "ba_ba", "hoodie"])
def test_pockets_stay_sewn_to_the_outside_of_the_front(run, kind):
    made = run("design.make", design={"kind": kind})
    run("sim.reset")
    was = heights(run, made)
    drape(run, made)
    now = heights(run, made)
    sewn = [name for name in was if name.startswith("Pocket")]
    assert sewn
    for name in sewn:
        assert now[name] == pytest.approx(was[name], abs=60), f"{name} from {was[name]} to {now[name]}"
    fronts = [t for p in made["panels"] if p["name"].startswith("Front") for t in worn_triangles(run, p["id"])]
    points = [q for p in made["panels"] if p["name"].startswith("Pocket") for q in run("sim.positions", panel=p["id"])["positions"]]
    over = [z - height for x, y, z in points for height in [depth_at(fronts, x, y)] if height is not None]
    assert len(over) > 0.8 * len(points)
    inside = [round(d, 1) for d in over if d < -3]
    assert len(inside) < 0.05 * len(over), f"{len(inside)} of {len(over)} points inside: {sorted(inside)[:8]}"


def creases(triangles):
    """The mean angle in degrees between neighbouring triangles."""
    normals, sides = [], {}
    for k, (a, b, c) in enumerate(triangles):
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
        size = math.sqrt(sum(x * x for x in n)) or 1.0
        normals.append([x / size for x in n])
        for p, q in ((a, b), (b, c), (c, a)):
            sides.setdefault(frozenset((tuple(p), tuple(q))), []).append(k)
    angles = [math.degrees(math.acos(max(-1.0, min(1.0, sum(x * y for x, y in zip(normals[s[0]], normals[s[1]])))))) for s in sides.values() if len(s) == 2]
    return sum(angles) / len(angles)


@pytest.mark.parametrize("kind", ["shirt", "hoodie", "jacket", "ba_ba", "ao_dai"])
def test_long_sleeves_hang_smooth(run, kind):
    made = run("design.make", design={"kind": kind})
    drape(run, made)
    sleeves = {p["name"]: creases(worn_triangles(run, p["id"])) for p in made["panels"] if p["name"].startswith("Sleeve")}
    assert len(sleeves) == 2
    assert max(sleeves.values()) < 20, sleeves


def test_the_seams_of_a_design_are_sewn_stitch_to_stitch(run):
    run("design.make", design={"kind": "jacket"})
    run("sim.reset")
    state = run("sim.step", frames=1)
    assert state["welded"]["merged"] > 100
    assert state["seam_gap"] == 0


def elbow(run):
    at = {j["name"]: j["posed_position"] for j in run("body.joints")["joints"]}
    arm = [at[n] for n in ("upperarm01.L", "lowerarm01.L", "wrist.L")]
    a, b = [[q[i] - p[i] for i in range(3)] for p, q in zip(arm, arm[1:])]
    size = math.dist(arm[0], arm[1]) * math.dist(arm[1], arm[2])
    return math.degrees(math.acos(sum(x * y for x, y in zip(a, b)) / size))


def test_a_library_body_stretches_its_arms_to_be_dressed_and_a_posed_one_is_left_alone(run):
    run("design.make", design={"kind": "shirt"})
    assert elbow(run) == pytest.approx(8, abs=1)
    run("body.pose", name="T")
    bent = elbow(run)
    assert bent > 20
    run("design.make", design={"kind": "hoodie"})
    assert elbow(run) == pytest.approx(bent, abs=0.1)


def test_pleats_lie_folded_in_three_layers(run):
    made = run("design.make", design={"kind": "pleated_skirt"})
    drape(run, made)
    points = [p for panel in made["panels"] if panel["name"].startswith("Skirt front") for p in run("sim.positions", panel=panel["id"])["positions"]]
    flat = {p["name"]: p["outline"] for p in run("pattern.get")["panels"]}["Skirt front"]
    drawn = max(n["p"][0] for n in flat) - min(n["p"][0] for n in flat)
    worn = max(p[0] for p in points) - min(p[0] for p in points)
    assert worn < 0.55 * drawn


def test_a_design_that_stretches_is_made_in_a_knit_unless_a_cloth_is_named(run):
    cloth = lambda: run("fabric.list")["fabrics"][0]["preset"]
    run("design.make", design={"kind": "hoodie"})
    assert cloth() == "cotton_jersey_knit"
    run("file.new")
    run("design.make", design={"kind": "shirt"})
    assert cloth() == "cotton_poplin_shirting"
    run("file.new")
    run("design.make", design={"kind": "hoodie"}, cloth="linen")
    assert cloth() == "linen"


@pytest.mark.parametrize(
    ("text", "kind", "neck"),
    [("áo sơ mi trắng tay dài", "shirt", "shirt"), ("áo bà ba nâu", "ba_ba", None), ("áo khoác có mũ", "jacket", "hood"), ("chân váy xếp ly đen", "pleated_skirt", None), ("grey hoodie", "hoodie", "hood"), ("black jumpsuit with wide legs", "jumpsuit", None)],
)
def test_a_sentence_names_the_garment(run, text, kind, neck):
    seen = run("design.read", text=text)
    assert seen["design"]["kind"] == kind and seen["unheard"] == []
    assert neck is None or seen["design"]["neck"] == neck


def test_a_sentence_is_told_what_this_garment_cannot_have(run):
    assert run("design.read", text="đầm xếp ly")["later"] == ["xếp ly"]
    assert run("design.read", text="chân váy xếp ly")["later"] == []


def test_a_shirt_with_sleeves_comes_to_rest(run):
    state = drape(run, run("sample.load", name="tshirt", force=True))
    assert state["kinetic_energy"] < 150_000


def test_a_body_that_is_not_there_leaves_the_project_as_it_was(client, run):
    reply = client.post("/api/engine/dispatch", json={"name": "design.make", "args": {"body": 5}}).json()
    assert (reply["ok"], reply["error"]["code"]) == (False, "not_found")
    assert run("body.list")["bodies"] == []


def test_undo_takes_back_the_body_that_a_design_brought(run):
    run("design.make", design={"kind": "skirt"})
    assert len(run("body.list")["bodies"]) == 1
    run("history.undo")
    assert run("body.list")["bodies"] == [] and panels(run) == {}


def test_asking_about_one_body_does_not_change_the_answer_for_the_first(run):
    run("body.load_default", name="MPFB2 Female")
    run("body.load_default", name="MPFB2 Male")
    first, second = (b["id"] for b in run("body.list")["bodies"])
    of = {i: run("design.preview", body=i)["sizes"] for i in (first, second)}
    assert of[first] != of[second]
    run("design.preview", body=second)
    assert run("design.preview")["sizes"] == of[first]


def test_a_garment_made_again_keeps_the_cloth_its_pieces_wear(run):
    made = run("design.make", design={"kind": "skirt"}, colour="#224466")
    silk = run("fabric.create", preset=run("fabric.presets")["presets"][-1]["id"])["fabric"]["id"]
    run("fabric.assign", fabric=silk, panels=[p["id"] for p in made["panels"]])
    run("design.make", design={"kind": "skirt", "length": 80})
    assert run("fabric.list")["default_fabric"] == silk


def test_the_project_remembers_its_design(run, tmp_path):
    run("design.make", design={"kind": "skirt", "flare": 80})
    path = str(tmp_path / "skirt.ffbrc")
    run("file.save", path=path)
    run("file.new")
    assert run("design.preview")["design"]["kind"] == "dress"
    run("file.open", path=path)
    now = run("design.preview")["design"]
    assert (now["kind"], now["flare"]) == ("skirt", 80)
    shorter = run("design.read", text="ngắn hơn")["design"]
    assert shorter["kind"] == "skirt" and shorter["length"] < now["length"]


def test_the_choices_say_whether_somebody_has_worked_on_the_garment(run):
    made = run("design.make", design={"kind": "skirt"}, cloth="linen", colour="#224466")
    run("sim.reset")
    now = run("design.options")["project"]
    assert (now["untouched"], now["cloth"], now["colour"]) == (True, "linen", "#224466")
    run("pattern.rename", panel=made["panels"][0]["id"], name="Mine")
    assert run("design.options")["project"]["untouched"] is False
    run("history.undo")
    assert run("design.options")["project"]["untouched"] is True
    run("fabric.update", id=run("fabric.list")["default_fabric"], look={"front": {"color": [0.2, 0.4, 0.6]}})
    now = run("design.options")["project"]
    assert (now["untouched"], now["colour"]) == (False, "#336699")


def test_looking_at_designs_changes_nothing(run):
    run("design.make", design={"kind": "top"})
    before = panels(run)
    run("design.read", text="chân váy đen dài")
    run("design.ideas", count=4, seed=3)
    run("design.preview", design={"kind": "trousers"})
    assert panels(run) == before


def test_a_design_that_cannot_be_worn_says_what_was_changed_and_why(run):
    seen = run("design.preview", design={"kind": "skirt", "flare": 0, "length": 85}, lang="vi")
    assert seen["wearable"]
    assert [c["because"] for c in seen["changes"]] == ["walk"] and seen["changes"][0]["text"]
    assert seen["design"]["flare"] > 0 or seen["design"]["slit"] > 0 or seen["design"]["length"] < 85


def test_nonsense_is_refused_and_leaves_the_garment(client, run):
    run("design.make", design={"kind": "top"})
    before = panels(run)
    for design in ({"kind": "hat"}, {"kind": "top", "length": 400}, {"wings": 2}):
        reply = client.post("/api/engine/dispatch", json={"name": "design.make", "args": {"design": design}}).json()
        assert (reply["ok"], reply["error"]["code"]) == (False, "bad_args")
    assert panels(run) == before


def test_a_design_prints_to_a4_pages_for_a_persons_own_measures(run, tmp_path):
    sizes = {}
    for bust in (80, 110):
        out = tmp_path / f"{bust}.pdf"
        told = run("design.print", path=str(out), design={"kind": "dress", "fit": 40}, measures={"height": 160, "bust": bust, "waist": bust - 18, "hip": bust + 6}, lang="vi")
        text = out.read_bytes().decode("ascii")
        assert text.startswith("%PDF-") and text.count("/MediaBox [0 0 595.2756 841.8898]") == told["pages"]
        sizes[bust] = (told["sizes"]["bust"], told["cloth"][0]["length_m"])
    assert sizes[110][0] - sizes[80][0] == pytest.approx(300, abs=1)
    assert sizes[110][1] >= sizes[80][1]


def test_a_size_left_out_follows_the_body_in_the_project(run, tmp_path):
    run("body.load_default")
    path = str(tmp_path / "dress.pdf")
    own = run("design.print", path=path, design={"kind": "dress"})["sizes"]
    tall = run("design.print", path=path, design={"kind": "dress"}, measures={"height": 180})["sizes"]
    assert tall["bust"] == pytest.approx(own["bust"], abs=5) and tall["length"] > own["length"]


def test_printing_leaves_the_project_alone(run, tmp_path):
    run("design.make", design={"kind": "skirt"})
    before = run("pattern.get")
    run("design.print", path=str(tmp_path / "skirt.pdf"))
    assert run("pattern.get") == before


@pytest.mark.parametrize("design", [{"kind": k} for k in KINDS] + [{"kind": "jacket", "neck": "hood"}], ids=lambda d: "-".join(d.values()))
def test_probe(run, capsys, design):
    import base64
    import json
    import zlib

    made = run("design.make", design=design)
    kind = "_".join(design.values())
    run("sim.reset")
    out, seen = {}, []
    for _ in range(8):
        state = run("sim.step", frames=10)
        look = {p["name"]: round(creases(worn_triangles(run, p["id"])), 1) for p in made["panels"]}
        seen.append([state["frame"], look, {k: state[k] for k in ("seam_gap", "welded", "kinetic_energy", "last")}])
    for p in made["panels"]:
        out[p["name"] + f" {p['id']}"] = {"t": run("mesh.get", panel=p["id"])["triangles"], "x": [[round(c, 1) for c in q] for q in run("sim.positions", panel=p["id"])["positions"]]}
    text = base64.b85encode(zlib.compress(json.dumps(out).encode(), 9)).decode()
    with capsys.disabled():
        for s in seen:
            print(f"\nPROBE {kind} {s}", flush=True)
        for k in range(0, len(text), 3000):
            print(f"\nDUMP {kind} {k:07d} {text[k:k + 3000]}", flush=True)
