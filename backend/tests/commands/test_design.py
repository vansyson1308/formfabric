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
    points = [p[1] for panel in made["panels"] for p in run("sim.positions", panel=panel["id"], decimate=9)["positions"]]
    return min(points), max(points)


def drape(run, made):
    run("sim.reset")
    low, high = heights(run, made)
    state = run("sim.step", frames=70)
    assert state["seam_gap"] < 4
    lowest, highest = heights(run, made)
    assert lowest == pytest.approx(low, abs=60) and highest == pytest.approx(high, abs=60)
    return state


@pytest.mark.parametrize("kind", ["top", "dress", "ao_dai", "skirt", "trousers"])
def test_every_kind_of_garment_hangs_where_it_was_drafted_with_its_seams_closed(run, kind):
    drape(run, run("design.make", design={"kind": kind}))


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
