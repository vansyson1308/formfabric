import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Design, Preview } from '../../../src/studio/api';
import { Studio } from '../../../src/studio/index';

const KNOBS = [{ id: 'length', label: 'Length', low: 'short', high: 'long' }, { id: 'flare', label: 'Skirt', low: 'straight', high: 'full' }];
const DRESS: Design = { kind: 'dress', neck: 'round', opening: true, stretch: 0, length: 45, flare: 40 };
const KINDS = [
  { id: 'dress', label: 'Dress', knobs: KNOBS, necks: [{ id: 'round', label: 'round neck' }, { id: 'v', label: 'V-neck' }], design: DRESS },
  { id: 'skirt', label: 'Skirt', knobs: KNOBS, necks: [], design: { kind: 'skirt', length: 40, flare: 40 } },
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
    sketch: [{ role: 'cloth', closed: true, points: [[0, 0], [flare, 0], [flare, 100], [0, 100]] }],
  };
}

interface Rig { studio: Studio; calls: Array<[string, Record<string, unknown>]>; made: ReturnType<typeof vi.fn>; root: HTMLElement }

function rig(project: { design: Design | null; panels: number } = { design: null, panels: 0 }): Rig {
  const calls: Rig['calls'] = [];
  const made = vi.fn();
  const answer = (name: string, args: Record<string, unknown>): unknown => {
    if (name === 'design.options') return { kinds: KINDS, project };
    if (name === 'design.preview') return preview(args.design as Design);
    if (name === 'design.read') return { ...preview({ ...DRESS, length: 80 }), heard: ['dài'], later: ['túi'], unheard: ['xyz'], colour: '#1c1c1e', cloth: 'linen' };
    if (name === 'design.ideas') return { ideas: [10, 60].map((length) => preview({ ...(args.design as Design), length })) };
    return {};
  };
  const studio = new Studio(document.body, {
    call: async <T>(name: string, args: object = {}) => { calls.push([name, args as Record<string, unknown>]); return answer(name, args as Record<string, unknown>) as T; },
    toast: vi.fn(),
    made,
  });
  return { studio, calls, made, root: studio.root };
}

const settled = async (): Promise<void> => { for (let i = 0; i < 20; i++) await Promise.resolve(); };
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
    click(root, '[data-colour="#2f6fb0"]');
    click(root, '[data-cloth="cotton_jersey_knit"]');
    await settled();
    click(root, '[data-a="make"]');
    await settled();
    const names = calls.map((c) => c[0]);
    expect(names.slice(-3)).toEqual(['design.make', 'sim.reset', 'sim.start']);
    expect(calls[calls.length - 3][1]).toMatchObject({ colour: '#2f6fb0', cloth: 'cotton_jersey_knit', design: { stretch: 0.25 } });
    expect(made).toHaveBeenCalledOnce();
    expect(studio.isOpen).toBe(false);
  });

  it('asks before it replaces a garment that is not a design', async () => {
    const { studio, root, calls } = rig({ design: null, panels: 4 });
    studio.open();
    await settled();
    click(root, '[data-a="make"]');
    await settled();
    expect(document.querySelector('#overlay-root .cv-dialog-title')?.textContent).toBe('Replace the open garment?');
    expect(calls.some((c) => c[0] === 'design.make')).toBe(false);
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
});
