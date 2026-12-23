import type { Preview, Stroke } from './api';

const NS = 'http://www.w3.org/2000/svg';
const HALF = 620;
const ORDER: Record<Stroke['role'], number> = { person: 0, under: 1, cloth: 2, line: 3 };

function path(s: Stroke): string {
  const at = s.points.map(([x, y]) => `${x} ${-y}`);
  return at.length ? `M${at.join('L')}${s.closed ? 'Z' : ''}` : '';
}

/** Draws a design's front view into an svg, reusing its paths so that a moving slider only changes their shape. */
export function drawSketch(svg: SVGSVGElement, look: Pick<Preview, 'sketch' | 'height' | 'summary'>, colour: string): void {
  const box = `${-HALF} ${-look.height - 20} ${2 * HALF} ${look.height + 40}`;
  if (svg.getAttribute('viewBox') !== box) svg.setAttribute('viewBox', box);
  svg.setAttribute('role', 'img');
  svg.setAttribute('aria-label', look.summary);
  svg.style.setProperty('--fs-cloth', colour);
  const strokes = [...look.sketch].sort((a, b) => ORDER[a.role] - ORDER[b.role]);
  while (svg.childElementCount > strokes.length) svg.lastElementChild?.remove();
  strokes.forEach((s, i) => {
    let node = svg.children[i] as SVGPathElement | undefined;
    if (!node) { node = document.createElementNS(NS, 'path'); svg.appendChild(node); }
    const cls = `fs-${s.role}`;
    if (node.getAttribute('class') !== cls) node.setAttribute('class', cls);
    const d = path(s);
    if (node.getAttribute('d') !== d) node.setAttribute('d', d);
  });
}

export function sketchBox(): SVGSVGElement {
  return document.createElementNS(NS, 'svg');
}
