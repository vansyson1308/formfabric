import './studio.css';
import { confirmAction } from '../ui/dialogs';
import { el, patchList, q, setChecked, setClass, setHidden, setText, setValue } from '../ui/dom';
import { icon } from '../ui/icons';
import { language, onLanguage, t } from '../ui/i18n';
import type { Call, Colour, Design, Kind, Options, Preview, Printed, Project, Reading } from './api';
import { drawSketch, sketchBox } from './sketch';

export interface StudioHooks {
  call: Call;
  toast(text: string, kind?: 'info' | 'error'): void;
  /** The garment is in the project and simulating; show it. */
  made(): void;
  /** Asks where to keep a file; null when the person changes their mind. */
  place(name: string): Promise<string | null>;
  /** A file is written; an app that keeps its files to itself offers a copy. */
  saved(path: string): void;
}

const PINK = '#ec8fb0';
const CLOTHS: ReadonlyArray<readonly [string, () => string, number]> = [
  ['cotton_poplin_shirting', () => t('Cotton'), 0],
  ['linen', () => t('Linen'), 0],
  ['silk_charmeuse_crepe', () => t('Silk'), 0],
  ['chiffon_georgette', () => t('Chiffon'), 0],
  ['denim_heavy_finished', () => t('Denim'), 0],
  ['cotton_jersey_knit', () => t('Jersey'), 0.25],
];
const KNIT = 'cotton_jersey_knit';
const EXAMPLES: Record<'vi' | 'en', string[]> = {
  vi: ['áo dài đỏ cổ thuyền tay loe', 'đầm xanh navy dài qua gối, xoè, cổ vuông', 'áo sơ mi trắng tay dài', 'áo bà ba nâu', 'áo hoodie rộng màu xám', 'chân váy xếp ly đen', 'quần ống rộng màu be'],
  en: ['red knee length dress, short sleeves', 'loose white T-shirt', 'grey hoodie', 'white shirt with long sleeves', 'black pleated skirt', 'navy jumpsuit, wide legs'],
};
const IDEAS = 6;
const TAPE: ReadonlyArray<readonly [string, () => string, number, number]> = [
  ['height', () => t('Height'), 120, 210],
  ['bust', () => t('Chest or bust'), 65, 160],
  ['waist', () => t('Waist'), 50, 160],
  ['hip', () => t('Hip'), 70, 170],
];
const two = (n: number): string => String(n).padStart(2, '0');
/** Day and minute for a file name, so that a new print never lands on an older one. */
const stamp = (d: Date): string => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}${two(d.getMinutes())}`;
const message = (e: unknown): string => (e instanceof Error ? e.message : String(e));
const lang = (): 'vi' | 'en' => (language() === 'vi' ? 'vi' : 'en');

interface KnobRow { root: HTMLElement; range: HTMLInputElement }

export class Studio {
  readonly root: HTMLElement;
  private kinds: Kind[] = [];
  private design: Design = { kind: 'dress' };
  private colours: Colour[] = [];
  private colour = PINK;
  private cloth = CLOTHS[0][0];
  /** Somebody chose the cloth, so a garment does not bring its own. */
  private chosen = false;
  private project: Project | null = null;
  private look: Preview | null = null;
  private seed = 1;
  private spread = 0.5;
  private asked = 0;
  /** Counts what the person did, so that an answer to something older is thrown away. */
  private turn = 0;
  private wanted: { hold?: string; released: boolean } | null = null;
  private running: Promise<void> | null = null;
  private busy = false;
  private readonly rows = new Map<string, KnobRow>();
  private readonly svg = sketchBox();
  private before: HTMLElement | null = null;

  constructor(host: HTMLElement, private readonly hooks: StudioHooks) {
    this.root = el('<section class="fs-studio" role="dialog" aria-modal="true" tabindex="-1" data-no-i18n hidden></section>');
    this.root.innerHTML =
      '<header class="fs-head" data-tauri-drag-region><h1 data-k="title"></h1><button class="cv-icon-btn" type="button" data-a="close"></button></header>' +
      '<div class="fs-stopped" data-k="stopped" role="alert" hidden><p></p><button class="cv-btn cv-btn-primary" type="button" data-a="again"></button></div>' +
      '<div class="fs-body" hidden><div class="fs-choose">' +
      '<form class="fs-say"><label for="fs-text" data-k="ask"></label><textarea id="fs-text" class="cv-input" rows="2" maxlength="600" dir="auto"></textarea>' +
      '<div class="fs-say-foot"><span class="fs-note" data-k="tongue" role="status"></span><button class="cv-btn cv-btn-primary" type="submit" data-k="draw"></button></div>' +
      '<div class="fs-examples" data-k="examples"></div></form>' +
      '<div class="fs-chips" data-k="kinds" role="group"></div><div class="fs-knobs" data-k="knobs"></div>' +
      '<div class="fs-group" data-k="neckbox"><h2 data-k="neckname"></h2><div class="fs-chips" data-k="necks" role="group"></div></div>' +
      '<div class="fs-group"><h2 data-k="colourname"></h2><div class="fs-colours" data-k="colours" role="group"></div></div>' +
      '<div class="fs-group"><h2 data-k="clothname"></h2><div class="fs-chips" data-k="cloths" role="group"></div></div>' +
      '<label class="fs-check" data-k="openbox"><input type="checkbox" data-k="opening"><span data-k="openingname"></span></label></div>' +
      '<div class="fs-stage"><div class="fs-sketch" data-k="sketch"></div><p class="fs-summary" data-k="summary" aria-live="polite"></p>' +
      '<div class="fs-tell" data-k="changed" role="status" hidden><h2></h2><ul></ul></div><div class="fs-tell is-quiet" data-k="tips" hidden><h2></h2><ul></ul></div>' +
      '<button class="cv-btn cv-btn-primary fs-make" type="button" data-a="make"></button>' +
      '<details class="fs-print"><summary data-k="printname"></summary><p class="fs-note" data-k="printnote"></p>' +
      `<div class="fs-tape">${TAPE.map(([id]) => `<label><span></span><input class="cv-input" type="text" inputmode="decimal" autocomplete="off" aria-describedby="fs-wrong" data-tape="${id}"></label>`).join('')}</div>` +
      '<p class="fs-wrong" id="fs-wrong" data-k="wrong" role="alert"></p><button class="cv-btn" type="button" data-a="print"></button>' +
      '<div role="status"><p class="fs-bought" data-k="bought"></p><div class="fs-printed" data-k="printed" hidden><h2></h2><ul></ul></div></div></details></div>' +
      '<div class="fs-ideas"><div class="fs-ideas-head"><h2 data-k="ideasname"></h2><button class="cv-btn" type="button" data-a="more"></button></div>' +
      '<div class="fs-far"><span data-k="near"></span><input type="range" min="0" max="100" step="5" value="50" data-k="spread"><span data-k="far"></span></div>' +
      '<div class="fs-grid" data-k="ideas"></div></div></div>';
    this.part('sketch').appendChild(this.svg);
    q(this.root, '[data-a="close"]').innerHTML = icon('close', 18);
    this.wire();
    this.words();
    onLanguage(() => { this.words(); if (this.isOpen) void this.load(); });
    host.appendChild(this.root);
  }

  get isOpen(): boolean { return !this.root.hidden; }

  open(): void {
    if (this.isOpen) return;
    this.before = document.activeElement as HTMLElement | null;
    setHidden(this.root, false);
    setClass(document.body, 'fs-open', true);
    this.root.focus({ preventScroll: true });
    void this.load();
  }

  /** The engine came back: fill the screen if it is still waiting. */
  retry(): void { if (this.isOpen && q(this.root, '.fs-body').hidden) void this.load(); }

  close(): void {
    if (!this.isOpen) return;
    setHidden(this.root, true);
    setClass(document.body, 'fs-open', false);
    this.before?.focus?.({ preventScroll: true });
  }

  private part<T extends HTMLElement = HTMLElement>(name: string): T { return q<T>(this.root, `[data-k="${name}"]`); }

  private words(): void {
    setText(this.part('title'), t('Design a garment'));
    this.root.setAttribute('aria-label', t('Design a garment'));
    const told = lang() === language() ? '' : 'en';
    for (const name of ['kinds', 'knobs', 'necks', 'summary', 'colours']) this.part(name).lang = told;
    for (const list of this.root.querySelectorAll<HTMLElement>('.fs-stage ul')) list.lang = told;
    setText(this.part('stopped').firstElementChild, t('The engine is not running'));
    setText(q(this.root, '[data-a="again"]'), t('Try again'));
    setText(this.part('ask'), t('Say what you would like to wear'));
    setText(this.part('tongue'), language() === 'vi' || language() === 'en' ? '' : t('Write it in Vietnamese or English'));
    setText(this.part('draw'), t('Draw it'));
    setText(this.part('neckname'), t('Neckline'));
    setText(this.part('colourname'), t('Color'));
    setText(this.part('clothname'), t('Fabric'));
    setText(this.part('openingname'), t('Opens with a zip or buttons'));
    setText(this.part('changed').firstElementChild, t('Changed so that it can be worn'));
    setText(this.part('printed').firstElementChild, t('Changed so that it can be worn'));
    setText(this.part('tips').firstElementChild, t('Good to know'));
    setText(this.part('ideasname'), t('Ideas'));
    setText(this.part('near'), t('Close to this'));
    setText(this.part('far'), t('Very different'));
    this.part('spread').setAttribute('aria-label', `${t('Close to this')} / ${t('Very different')}`);
    setText(q(this.root, '[data-a="more"]'), t('Other ideas'));
    setText(q(this.root, '[data-a="make"]'), t('Make it'));
    setText(this.part('printname'), t('Print the pattern and sew it yourself'));
    setText(this.part('printnote'), t('Your measures in cm. Leave them empty to use the body on screen.'));
    setText(q(this.root, '[data-a="print"]'), t('Save A4 pages (PDF)'));
    for (const [id, name] of TAPE) setText(this.tape(id).previousElementSibling, name());
    const close = q(this.root, '[data-a="close"]');
    close.title = t('Close');
    close.setAttribute('aria-label', t('Close'));
    patchList(this.part('examples'), EXAMPLES[lang()], {
      key: (x) => x,
      create: () => el('<button class="fs-example" type="button"></button>'),
      update: (n, x) => { setText(n, x); n.dataset.say = x; },
    });
    patchList(this.part('cloths'), CLOTHS.map((c) => ({ id: c[0], label: c[1]() })), this.chips('cloth', () => this.cloth));
    this.paintColours();
  }

  private chips(kind: string, now: () => string | undefined): { key: (x: { id: string }) => string; create: () => HTMLElement; update: (n: HTMLElement, x: { id: string; label: string }) => void } {
    return {
      key: (x) => x.id,
      create: () => el('<button class="cv-chip" type="button"></button>'),
      update: (n, x) => { setText(n, x.label); n.dataset[kind] = x.id; const on = now() === x.id; setClass(n, 'is-active', on); n.setAttribute('aria-pressed', String(on)); },
    };
  }

  private paintColours(): void {
    const own = !this.colours.some((c) => c.id === this.colour);
    patchList(this.part('colours'), this.colours, {
      key: (c) => c.id,
      create: () => el('<button class="fs-colour" type="button"></button>'),
      update: (n, c) => {
        n.dataset.colour = c.id;
        n.style.background = c.id;
        n.title = c.label;
        n.setAttribute('aria-label', c.label);
        setClass(n, 'is-active', c.id === this.colour);
        n.setAttribute('aria-pressed', String(c.id === this.colour));
      },
    });
    let any = this.root.querySelector<HTMLInputElement>('[data-k="anycolour"]');
    if (!any) {
      any = el<HTMLInputElement>('<input type="color" class="fs-colour" data-k="anycolour">');
      any.addEventListener('input', () => { this.colour = (any as HTMLInputElement).value; this.paint(); });
      this.part('colours').after(any);
    }
    any.setAttribute('aria-label', t('Any other color'));
    any.title = t('Any other color');
    setClass(any, 'is-active', own);
    setValue(any, this.colour);
  }

  private wire(): void {
    this.root.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && !e.isComposing) { e.preventDefault(); this.close(); }
      if (e.key === 'Tab') this.keepFocus(e);
      e.stopPropagation();
    });
    this.root.addEventListener('click', (e) => {
      const at = (e.target as HTMLElement).closest<HTMLElement>('button');
      if (!at) return;
      const { a, say, kind, neck, colour, cloth, idea } = at.dataset;
      if (a === 'close') this.close();
      else if (a === 'make') void this.make();
      else if (a === 'again') void this.load();
      else if (a === 'print') void this.print();
      else if (a === 'more') { this.seed += 1; void this.ideas(); }
      else if (say) { this.text.value = say; void this.read(); }
      else if (kind) this.start(kind);
      else if (neck) this.change({ neck });
      else if (colour) { this.colour = colour; this.paint(); }
      else if (cloth) this.pickCloth(cloth);
      else if (idea) this.take(JSON.parse(idea) as Design);
    });
    q(this.root, '.fs-tape').addEventListener('input', () => this.forget());
    q(this.root, 'form').addEventListener('submit', (e) => { e.preventDefault(); void this.read(); });
    this.text.addEventListener('keydown', (e) => { if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); void this.read(); } });
    this.part<HTMLInputElement>('opening').addEventListener('change', (e) => this.change({ opening: (e.target as HTMLInputElement).checked }));
    this.part<HTMLInputElement>('spread').addEventListener('change', (e) => { this.spread = (e.target as HTMLInputElement).valueAsNumber / 100; void this.ideas(); });
  }

  private keepFocus(e: KeyboardEvent): void {
    const all = [...this.root.querySelectorAll<HTMLElement>('button, input, textarea')].filter((n) => !n.hasAttribute('disabled') && !n.closest('[hidden]'));
    const first = all[0], last = all[all.length - 1];
    if (e.shiftKey && (document.activeElement === first || document.activeElement === this.root)) { e.preventDefault(); last?.focus(); }
    else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first?.focus(); }
  }

  private get text(): HTMLTextAreaElement { return q<HTMLTextAreaElement>(this.root, 'textarea'); }

  private tape(id: string): HTMLInputElement { return q<HTMLInputElement>(this.root, `[data-tape="${id}"]`); }

  /** Reads the choices and the open project. What the person was working on stays, unless another design was opened. */
  private async load(): Promise<void> {
    const turn = ++this.turn;
    try {
      const o = await this.hooks.call<Options>('design.options', { lang: lang() });
      if (turn !== this.turn) return;
      this.kinds = o.kinds;
      this.colours = o.colours;
      const was = this.project;
      this.project = o.project;
      const { design, cloth, colour } = o.project;
      if (design) {
        const other = !this.look || JSON.stringify(design) !== JSON.stringify(was?.design);
        if (other) this.design = design;
        if (other || cloth !== was?.cloth) { this.cloth = cloth ?? ''; this.chosen = true; }
        if (other || colour !== was?.colour) this.colour = colour ?? this.colour;
      } else if (!this.look) this.design = { ...(this.kindOf('dress')?.design ?? this.design) };
      await this.refresh();
      this.waiting(!this.look);
      if (this.look) await this.ideas();
    } catch (err) {
      if (turn !== this.turn) return;
      this.waiting(true);
      this.hooks.toast(message(err), 'error');
    }
  }

  private waiting(on: boolean): void {
    setHidden(this.part('stopped'), !on);
    setHidden(q(this.root, '.fs-body'), on);
    const at = document.activeElement;
    if (at?.closest('[hidden]') && this.root.contains(at)) this.root.focus({ preventScroll: true });
  }

  private kindOf(id: string): Kind | undefined { return this.kinds.find((k) => k.id === id); }

  private start(kind: string): void {
    const k = this.kindOf(kind);
    if (k && (kind !== this.design.kind || kind !== this.look?.design.kind)) this.take({ ...k.design, stretch: this.chosen ? this.design.stretch : k.design.stretch });
    this.suit();
  }

  /** The usual cloth of the design, a knit for one that stretches, as long as nobody chose another. */
  private suit(): void {
    if (!this.chosen) this.cloth = Number(this.design.stretch ?? 0) >= 0.1 ? KNIT : CLOTHS[0][0];
  }

  private take(design: Design): void {
    this.design = design;
    void this.refresh().then(() => this.ideas());
  }

  private change(part: Partial<Design>): void {
    this.take({ ...this.design, ...part });
  }

  private pickCloth(id: string): void {
    this.cloth = id;
    this.chosen = true;
    this.change({ stretch: CLOTHS.find((c) => c[0] === id)?.[2] ?? 0 });
  }

  /** Asks for the newest design only: while one answer is on its way, later wishes replace each other. A slider that is
   *  still held is drawn as it was asked for; once released, the design becomes the wearable version of it. */
  private refresh(hold?: string, released = true): Promise<void> {
    this.turn += 1;
    this.forget();
    this.wanted = { hold, released };
    this.running ??= this.follow();
    return this.running;
  }

  private async follow(): Promise<void> {
    while (this.wanted) {
      const { hold, released } = this.wanted;
      const turn = this.turn;
      this.wanted = null;
      try {
        const look = await this.hooks.call<Preview>('design.preview', { design: this.design, ...(hold ? { hold } : {}), lang: lang() });
        if (turn === this.turn) this.show(look, released ? undefined : hold);
      } catch (err) { if (turn === this.turn) this.hooks.toast(message(err), 'error'); }
    }
    this.running = null;
  }

  private async read(): Promise<void> {
    const text = this.text.value.trim();
    if (!text) { this.text.focus(); return; }
    const turn = ++this.turn;
    this.forget();
    this.wanted = null;
    try {
      const r = await this.hooks.call<Reading>('design.read', { text, design: this.design, lang: lang() });
      if (turn !== this.turn) return;
      if (r.colour) this.colour = r.colour;
      if (r.cloth) { this.cloth = r.cloth; this.chosen = true; }
      for (const [id] of TAPE) if (r.measures?.[id]) { this.tape(id).value = String(r.measures[id] / 10); q<HTMLDetailsElement>(this.root, '.fs-print').open = true; }
      this.design = r.design;
      this.suit();
      this.show(r);
      const missed = [
        r.later.length ? t('Not possible yet: {words}').replace('{words}', r.later.join(', ')) : '',
        r.unheard.length ? t('Not understood: {words}').replace('{words}', r.unheard.join(', ')) : '',
      ].filter(Boolean).join('. ');
      setText(this.part('tongue'), missed);
      await this.ideas();
    } catch (err) { if (turn === this.turn) this.hooks.toast(message(err), 'error'); }
  }

  /** While a slider is held it keeps what the person chose; everything else shows what was made of it. */
  private show(look: Preview, held?: string): void {
    this.look = look;
    if (!held) this.design = look.design;
    this.paint(held);
  }

  private paint(held?: string): void {
    const look = this.look;
    if (!look) return;
    const kind = this.kindOf(look.design.kind);
    drawSketch(this.svg, look, this.colour);
    setText(this.part('summary'), look.summary);
    this.list('changed', look.changes.map((c) => c.text));
    this.list('tips', look.findings.map((f) => f.text));
    patchList(this.part('kinds'), this.kinds, this.chips('kind', () => look.design.kind));
    setHidden(this.part('neckbox'), !kind?.necks.length);
    patchList(this.part('necks'), kind?.necks ?? [], this.chips('neck', () => look.design.neck));
    patchList(this.part('cloths'), CLOTHS.map((c) => ({ id: c[0], label: c[1]() })), this.chips('cloth', () => this.cloth));
    setHidden(this.part('openbox'), !look.may_zip);
    setChecked(this.part<HTMLInputElement>('opening'), look.design.opening === true);
    this.paintKnobs(kind, look.design, held);
    this.paintColours();
    for (const svg of this.root.querySelectorAll<SVGSVGElement>('.fs-idea svg')) svg.style.setProperty('--fs-cloth', this.colour);
  }

  private list(name: 'changed' | 'tips' | 'printed', lines: string[]): void {
    const box = this.part(name);
    setHidden(box, !lines.length);
    patchList(q(box, 'ul'), [...new Set(lines)], { key: (x) => x, create: () => el('<li></li>'), update: (n, x) => setText(n, x) });
  }

  private paintKnobs(kind: Kind | undefined, design: Design, held?: string): void {
    const host = this.part('knobs');
    const knobs = kind?.knobs ?? [];
    patchList(host, knobs, {
      key: (k) => k.id,
      create: (k) => {
        const root = el('<label class="fs-knob"><span class="fs-knob-name"></span><input type="range" min="0" max="100" step="1"><span class="fs-knob-ends"><span></span><span></span></span></label>');
        const range = q<HTMLInputElement>(root, 'input');
        range.addEventListener('input', () => { this.design = { ...this.design, [k.id]: range.valueAsNumber }; void this.refresh(k.id, false); });
        range.addEventListener('change', () => { void this.refresh(k.id).then(() => this.ideas()); });
        this.rows.set(k.id, { root, range });
        return root;
      },
      update: (n, k) => {
        setText(q(n, '.fs-knob-name'), k.label);
        const ends = q(n, '.fs-knob-ends').children;
        setText(ends[0], k.low);
        setText(ends[1], k.high);
      },
    });
    for (const k of knobs) {
      const row = this.rows.get(k.id);
      if (!row || k.id === held) continue;
      const v = String(design[k.id] ?? 0);
      if (row.range.value !== v) row.range.value = v;
      setClass(row.root, 'is-moved', !!this.look?.changes.some((c) => c.knob === k.id));
    }
  }

  private async ideas(): Promise<void> {
    const mine = ++this.asked;
    try {
      const got = await this.hooks.call<{ ideas: Preview[] }>('design.ideas', { design: this.design, count: IDEAS, seed: this.seed, spread: this.spread, lang: lang() });
      if (mine !== this.asked) return;
      patchList(this.part('ideas'), got.ideas.map((look, i) => ({ look, key: String(i) })), {
        key: (x) => x.key,
        create: () => { const b = el('<button class="fs-idea" type="button"></button>'); b.appendChild(sketchBox()); return b; },
        update: (n, x) => {
          drawSketch(n.firstElementChild as unknown as SVGSVGElement, x.look, this.colour);
          n.dataset.idea = JSON.stringify(x.look.design);
          n.title = x.look.summary;
          n.setAttribute('aria-label', x.look.summary);
        },
      });
    } catch (err) { if (mine === this.asked) this.hooks.toast(message(err), 'error'); }
  }

  private async make(): Promise<void> {
    if (this.busy) return;
    const button = q<HTMLButtonElement>(this.root, '[data-a="make"]');
    this.work(button, true);
    try {
      await this.running;
      const { project } = await this.hooks.call<Options>('design.options', { lang: lang() });
      if (project.panels > 0 && !project.untouched && !(await confirmAction(t('Replace the open garment?'), t('This design will replace the open garment. Undo brings it back.'), t('Replace'), false, t('Cancel')))) return;
      const kept = (mine: string | null, now: string | null, seen?: string | null): boolean => project.design !== null && (mine === now || mine === seen);
      await this.hooks.call('design.make', {
        design: this.design,
        ...(!this.cloth || kept(this.cloth, project.cloth, this.project?.cloth) ? {} : { cloth: this.cloth }),
        ...(kept(this.colour, project.colour, this.project?.colour) ? {} : { colour: this.colour }),
        lang: lang(),
      });
      await this.hooks.call('sim.reset');
      await this.hooks.call('sim.start');
      this.close();
      this.hooks.made();
      this.hooks.toast(t('The garment is being sewn on the body.'));
    } catch (err) {
      this.hooks.toast(message(err), 'error');
    } finally { this.work(button, false); }
  }

  /** A button that is at work keeps the focus, so it is marked and not disabled. */
  private work(button: HTMLButtonElement, on: boolean): void {
    this.busy = on;
    button.setAttribute('aria-disabled', String(on));
    setClass(this.root, 'is-making', on);
  }

  /** The sizes typed in, in centimetres; null, with the reason on screen, when one cannot be a person's. */
  private sizes(): Record<string, number> | null {
    const out: Record<string, number> = {};
    let wrong: HTMLInputElement | null = null;
    setText(this.part('wrong'), '');
    for (const [id, name, low, high] of TAPE) {
      const input = this.tape(id);
      const text = input.value.trim().replace(',', '.');
      const cm = Number(text);
      const bad = text !== '' && !(cm >= low && cm <= high);
      input.setAttribute('aria-invalid', String(bad));
      if (bad && !wrong) {
        wrong = input;
        setText(this.part('wrong'), t('{name} has to be between {low} and {high} cm.').replace('{name}', name()).replace('{low}', String(low)).replace('{high}', String(high)));
      }
      if (text !== '' && !bad) out[id] = cm;
    }
    wrong?.focus();
    return wrong ? null : out;
  }

  /** What was printed, and the cloth to buy for it, belongs to one design and one set of sizes. */
  private forget(): void {
    this.list('printed', []);
    setText(this.part('bought'), '');
  }

  private async print(): Promise<void> {
    if (this.busy) return;
    const button = q<HTMLButtonElement>(this.root, '[data-a="print"]');
    this.forget();
    const measures = this.sizes();
    if (!measures) return;
    this.work(button, true);
    try {
      await this.running;
      const path = await this.hooks.place(`${this.kindOf(this.design.kind)?.label ?? 'FormFabric'} ${stamp(new Date())}.pdf`);
      if (!path) return;
      const r = await this.hooks.call<Printed>('design.print', { path, design: this.design, ...(Object.keys(measures).length ? { measures } : {}), lang: lang() });
      this.hooks.saved(r.path);
      this.list('printed', r.changes.map((c) => c.text));
      const [cloth] = r.cloth;
      const words: Record<string, string> = { pages: String(r.pages), path: r.path, metres: cloth.length_m.toLocaleString(language()), width: cloth.width_m.toLocaleString(language()) };
      setText(this.part('bought'), t('{pages} A4 pages saved to {path}. Buy about {metres} m of cloth {width} m wide.').replace(/\{(\w+)\}/g, (all, word: string) => words[word] ?? all));
    } catch (err) {
      this.hooks.toast(message(err), 'error');
    } finally { this.work(button, false); }
  }
}
