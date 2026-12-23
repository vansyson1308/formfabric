import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Design, Preview, Project } from '../../../src/studio/api';
import { Studio } from '../../../src/studio/index';

const KNOBS = [{ id: 'length', label: 'Length', low: 'short', high: 'long' }, { id: 'flare', label: 'Skirt', low: 'straight', high: 'full' }];
const DRESS: Design = { kind: 'dress', neck: 'round', opening: true, stretch: 0, length: 45, flare: 40 };
const KINDS = [
  { id: 'dress', label: 'Dress', knobs: KNOBS, necks: [{ id: 'round', label: 'round neck' }, { id: 'v', label: 'V-neck' }], design: DRESS },
  { id: 'skirt', label: 'Skirt', knobs: KNOBS, necks: [], design: { kind: 'skirt', length: 40, flare: 40 } },
  { id: 'hoodie', label: 'Hoodie', knobs: KNOBS, necks: [{ id: 'hood', label: 'hood' }], design: { kind: 'hoodie', neck: 'hood', opening: false, stretch: 0.15, length: 45, flare: 40 } },
];

/** An engine that needs a skirt of at least 30 flare to walk in, and draws a square as wide as the flare. */
function preview(design: Design): Preview {
  const asked = Number(design.flare ?? 0);
  const flare = Math.max(30, asked);
  return {
    design: { ...design, flare },
    wearable: true,
    summary: `${design.kind} ${design.length}`,
    changes: asked < 30 ? [{ because: 'walk', text: 'Wider at the hem, so you can walk', knob: 'flare' }] : [],
    findings: [],
    height: 1600,
    may_zip: design.kind !== 'hoodie',
    sketch: [{ role: 'cloth', closed: true, points: [[0, 0], [flare, 0], [flare, 100], [0, 100]] }],
  };
}

const COLOURS = [{ id: '#ec8fb0', label: 'pink' }, { id: '#2f6fb7', label: 'blue' }];
const EMPTY: Project = { design: null, panels: 0, untouched: false, cloth: null, colour: null };

interface Rig {
  studio: Studio;
  calls: Array<[string, Record<string, unknown>]>;
  made: ReturnType<typeof vi.fn>;
  toast: ReturnType<typeof vi.fn>;
  root: HTMLElement;
  /** What `design.options` says of the open project. */
  project: Project;
  /** Commands that fail as long as they are in here. */
  broken: Set<string>;
  /** Answers held back, by command, until they are let go. */
  held: Map<string, Array<() => void>>;
}

function rig(open: Partial<Project> = {}, folder: string | null = '/home/me/'): Rig {
  const project = { ...EMPTY, ...open };
  const broken: Rig['broken'] = new Set();
  const held: Rig['held'] = new Map();
  const calls: Rig['calls'] = [];
  const made = vi.fn();
  const toast = vi.fn();
  const answer = (name: string, args: Record<string, unknown>): unknown => {
    if (name === 'design.options') return { kinds: KINDS, colours: COLOURS, project: { ...project } };
    if (name === 'design.preview') return preview(args.design as Design);
    if (name === 'design.read') return { ...preview({ ...DRESS, length: 80 }), heard: ['dài'], later: ['túi'], unheard: ['xyz'], colour: '#1c1c1e', cloth: 'linen' };
    if (name === 'design.print') return { path: args.path, pages: 18, changes: [{ text: 'Added a zip so you can put it on.' }], cloth: [{ width_m: 1.5, length_m: 1.4 }] };
    if (name === 'design.ideas') return { ideas: [10, 60].map((length) => preview({ ...(args.design as Design), length })) };
    return {};
  };
  const studio = new Studio(document.body, {
    call: async <T>(name: string, args: object = {}) => {
      calls.push([name, args as Record<string, unknown>]);
      const gate = held.get(name);
      if (gate) await new Promise<void>((go) => { gate.push(go); });
      if (broken.has(name)) throw new Error(`${name} failed`);
      return answer(name, args as Record<string, unknown>) as T;
    },
    toast,
    made,
    place: async (name) => folder && folder + name,
    saved: vi.fn(),
  });
  return { studio, calls, made, toast, root: studio.root, project, broken, held };
}

const settled = async (): Promise<void> => { for (let i = 0; i < 40; i++) await Promise.resolve(); };
const click = (root: HTMLElement, sel: string): void => { (root.querySelector(sel) as HTMLElement).click(); };
const cloth = (root: HTMLElement): string => root.querySelector('.fs-sketch .fs-cloth')?.getAttribute('d') ?? '';

describe('the design screen', () => {
  beforeEach(() => { document.body.innerHTML = '<div id="overlay-root"></div>'; });
  afterEach(() => { document.body.className = ''; });

  it('opens on a dress with its choices, a drawing and ideas', async () => {
    const { studio, root } = rig();
    studio.open();
    await settled();
    expect([...root.querySelectorAll('.fs-knob-name')].map((n) => n.textContent)).toEqual(['Length', 'Skirt']);
    expect(cloth(root)).toContain('40 ');
    expect(root.querySelectorAll('.fs-idea')).toHaveLength(2);
  });

  it('goes on with the design the open project was made from', async () => {
    const { studio, root } = rig({ design: { kind: 'skirt', length: 70, flare: 55 }, panels: 3 });
    studio.open();
    await settled();
    expect(root.querySelector('[data-k="summary"]')?.textContent).toBe('skirt 70');
    expect(root.querySelector<HTMLElement>('[data-k="neckbox"]')?.hidden).toBe(true);
  });

  it('keeps a slider where the person holds it, and moves it to the wearable place when let go, saying why', async () => {
    const { studio, root } = rig();
    studio.open();
    await settled();
    const flare = root.querySelectorAll<HTMLInputElement>('.fs-knob input')[1];
    flare.value = '5';
    flare.dispatchEvent(new Event('input'));
    await settled();
    expect(flare.value).toBe('5');
    expect(cloth(root)).toContain('30 ');
    flare.dispatchEvent(new Event('change'));
    await settled();
    expect(flare.value).toBe('30');
    expect(root.querySelector('[data-k="changed"] li')?.textContent).toBe('Wider at the hem, so you can walk');
  });

  it('moves the slider to the wearable place when it is dragged and let go in one step', async () => {
    const { studio, root } = rig();
    studio.open();
    await settled();
    const flare = root.querySelectorAll<HTMLInputElement>('.fs-knob input')[1];
    flare.value = '5';
    flare.dispatchEvent(new Event('input'));
    flare.dispatchEvent(new Event('change'));
    await settled();
    expect(flare.value).toBe('30');
  });

  it('throws away an answer that comes after something newer was asked for', async () => {
    const { studio, root, held } = rig();
    studio.open();
    await settled();
    held.set('design.read', []);
    root.querySelector('textarea')!.value = 'đầm dài';
    root.querySelector('form')!.dispatchEvent(new Event('submit', { cancelable: true }));
    await settled();
    click(root, '[data-kind="skirt"]');
    await settled();
    held.get('design.read')!.forEach((go) => go());
    await settled();
    expect(root.querySelector('[data-k="summary"]')?.textContent).toBe('skirt 40');
  });

  it('goes on after a drawing that failed', async () => {
    const { studio, root, broken } = rig();
    studio.open();
    await settled();
    broken.add('design.preview');
    click(root, '[data-kind="skirt"]');
    await settled();
    broken.clear();
    const length = root.querySelector<HTMLInputElement>('.fs-knob input')!;
    length.value = '70';
    length.dispatchEvent(new Event('input'));
    length.dispatchEvent(new Event('change'));
    await settled();
    expect(root.querySelector('[data-k="summary"]')?.textContent).toBe('skirt 70');
  });

  it('says so when the engine is not there, offers nothing to make, and fills when it is tried again', async () => {
    const { studio, root, broken } = rig();
    broken.add('design.options');
    studio.open();
    await settled();
    const body = root.querySelector<HTMLElement>('.fs-body')!;
    expect([body.hidden, root.querySelector<HTMLElement>('[data-k="stopped"]')!.hidden]).toEqual([true, false]);
    broken.clear();
    click(root, '[data-a="again"]');
    await settled();
    expect([body.hidden, root.querySelector<HTMLElement>('[data-k="stopped"]')!.hidden]).toEqual([false, true]);
    expect(root.querySelectorAll('.fs-idea')).toHaveLength(2);
  });

  it('takes the stretch of a garment meant for a knit, and offers no zip where it is pulled on', async () => {
    const { studio, root, calls } = rig();
    studio.open();
    await settled();
    const box = root.querySelector<HTMLElement>('[data-k="openbox"]');
    expect(box?.hidden).toBe(false);
    [...root.querySelectorAll<HTMLButtonElement>('[data-k="kinds"] button')].find((b) => b.textContent === 'Hoodie')?.click();
    await settled();
    expect(calls.filter((c) => c[0] === 'design.preview').at(-1)?.[1].design).toMatchObject({ kind: 'hoodie', stretch: 0.15 });
    expect(box?.hidden).toBe(true);
    expect(root.querySelector('[data-k="cloths"] [aria-pressed="true"]')?.textContent).toBe('Jersey');
  });

  it('draws what a sentence says and tells what it could not do', async () => {
    const { studio, root, calls } = rig();
    studio.open();
    await settled();
    root.querySelector('textarea')!.value = 'đầm dài có túi xyz';
    root.querySelector('form')!.dispatchEvent(new Event('submit', { cancelable: true }));
    await settled();
    expect(calls.find((c) => c[0] === 'design.read')?.[1]).toMatchObject({ text: 'đầm dài có túi xyz', design: DRESS });
    expect(root.querySelector('[data-k="summary"]')?.textContent).toBe('dress 80');
    const told = root.querySelector('[data-k="tongue"]')?.textContent ?? '';
    expect(told).toContain('túi');
    expect(told).toContain('xyz');
  });

  it('makes the design in its colour and cloth, starts the drape and gives way to the garment', async () => {
    const { studio, root, calls, made } = rig();
    studio.open();
    await settled();
    click(root, '[data-colour="#2f6fb7"]');
    click(root, '[data-cloth="cotton_jersey_knit"]');
    await settled();
    click(root, '[data-a="make"]');
    await settled();
    const names = calls.map((c) => c[0]);
    expect(names.slice(-3)).toEqual(['design.make', 'sim.reset', 'sim.start']);
    expect(calls[calls.length - 3][1]).toMatchObject({ colour: '#2f6fb7', cloth: 'cotton_jersey_knit', design: { stretch: 0.25 } });
    expect(made).toHaveBeenCalledOnce();
    expect(studio.isOpen).toBe(false);
  });

  it('leaves the cloth and colour of an open design as they are, and does not ask when nobody has worked on it', async () => {
    const { studio, root, calls } = rig({ design: DRESS, panels: 5, untouched: true, cloth: 'linen', colour: '#224466' });
    studio.open();
    await settled();
    expect(root.querySelector('[data-cloth="linen"]')?.getAttribute('aria-pressed')).toBe('true');
    click(root, '[data-a="make"]');
    await settled();
    const sent = calls.find((c) => c[0] === 'design.make')?.[1];
    expect(sent).toBeDefined();
    expect(sent).not.toHaveProperty('cloth');
    expect(sent).not.toHaveProperty('colour');
  });

  it('makes nothing when it cannot tell what would be replaced', async () => {
    const { studio, root, calls, broken } = rig();
    studio.open();
    await settled();
    broken.add('design.options');
    click(root, '[data-a="make"]');
    await settled();
    expect(calls.some((c) => c[0] === 'design.make')).toBe(false);
    expect(studio.isOpen).toBe(true);
  });

  it.each([
    ['is not a design', { design: null, panels: 4 }],
    ['is a design somebody has worked on', { design: DRESS, panels: 5 }],
  ])('asks before it replaces a garment that %s', async (_, open) => {
    const { studio, root, calls } = rig(open);
    const made = (): boolean => calls.some((c) => c[0] === 'design.make');
    const answer = (label: string): void => [...document.querySelectorAll<HTMLButtonElement>('.cv-dialog button')].find((b) => b.textContent === label)!.click();
    studio.open();
    await settled();
    click(root, '[data-a="make"]');
    await settled();
    expect(document.querySelector('#overlay-root .cv-dialog-title')?.textContent).toBe('Replace the open garment?');
    answer('Cancel');
    await settled();
    expect([made(), studio.isOpen]).toEqual([false, true]);
    click(root, '[data-a="make"]');
    await settled();
    answer('Replace');
    await settled();
    expect([made(), studio.isOpen]).toEqual([true, false]);
  });

  it('takes over a colour the garment was given outside the screen', async () => {
    const open: Partial<Project> = { design: DRESS, panels: 5, untouched: true, cloth: 'linen', colour: '#ec8fb0' };
    const { studio, root, project, calls } = rig(open);
    studio.open();
    await settled();
    studio.close();
    project.colour = '#2f6fb7';
    studio.open();
    await settled();
    expect(root.querySelector('[data-colour="#2f6fb7"]')?.getAttribute('aria-pressed')).toBe('true');
    click(root, '[data-a="make"]');
    await settled();
    expect(calls.find((c) => c[0] === 'design.make')?.[1]).not.toHaveProperty('colour');
  });

  it('fills again when the engine comes back, and keeps the focus on the screen', async () => {
    const { studio, root, broken } = rig();
    studio.open();
    await settled();
    studio.close();
    broken.add('design.options');
    studio.open();
    await settled();
    root.querySelector<HTMLElement>('[data-a="again"]')!.focus();
    broken.clear();
    studio.retry();
    await settled();
    expect(root.querySelector<HTMLElement>('.fs-body')!.hidden).toBe(false);
    expect(document.activeElement).toBe(root);
  });

  it('taking an idea makes it the design, and Escape closes the screen', async () => {
    const { studio, root } = rig();
    studio.open();
    await settled();
    click(root, '.fs-idea:nth-child(2)');
    await settled();
    expect(root.querySelector('[data-k="summary"]')?.textContent).toBe('dress 60');
    root.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(studio.isOpen).toBe(false);
  });

  it('prints the design for the measures typed in and says how many pages and how much cloth', async () => {
    const r = rig();
    r.studio.open();
    await settled();
    for (const [id, cm] of [['height', '158'], ['bust', '86,5']]) (r.root.querySelector(`[data-tape="${id}"]`) as HTMLInputElement).value = cm;
    click(r.root, '[data-a="print"]');
    await settled();
    const [, args] = r.calls.filter(([name]) => name === 'design.print')[0];
    expect(args).toMatchObject({ path: expect.stringMatching(/^\/home\/me\/Dress \d{4}-\d\d-\d\d \d{4}\.pdf$/), design: DRESS, measures: { height: 158, bust: 86.5 } });
    expect(r.root.querySelector('[data-k="bought"]')?.textContent).toMatch(/18 .*\/home\/me\/Dress .*\.pdf.*1\.4 m.*1\.5 m/);
    expect(r.root.querySelector('[data-k="printed"] li')?.textContent).toBe('Added a zip so you can put it on.');
    click(r.root, '[data-kind="skirt"]');
    await settled();
    expect(r.root.querySelector('[data-k="bought"]')?.textContent).toBe('');
    expect(r.root.querySelector<HTMLElement>('[data-k="printed"]')?.hidden).toBe(true);
  });

  it('prints nothing when no place is chosen or a measure cannot be right', async () => {
    const away = rig(undefined, null);
    away.studio.open();
    await settled();
    click(away.root, '[data-a="print"]');
    await settled();
    expect(away.calls.map(([name]) => name)).not.toContain('design.print');
    const odd = rig();
    odd.studio.open();
    await settled();
    (odd.root.querySelector('[data-tape="waist"]') as HTMLInputElement).value = '670';
    click(odd.root, '[data-a="print"]');
    await settled();
    expect(odd.calls.map(([name]) => name)).not.toContain('design.print');
    expect(odd.root.querySelector('[data-k="wrong"]')?.textContent).toBe('Waist has to be between 50 and 160 cm.');
    expect((odd.root.querySelector('[data-tape="waist"]') as HTMLInputElement).value).toBe('670');
  });
});
