export type Design = { kind: string; neck?: string; opening?: boolean; stretch?: number } & Record<string, string | number | boolean | undefined>;

export interface Knob { id: string; label: string; low: string; high: string }

export interface Kind { id: string; label: string; knobs: Knob[]; necks: Array<{ id: string; label: string }>; design: Design }

export interface Options { kinds: Kind[]; project: { design: Design | null; panels: number } }

export interface Stroke { role: 'person' | 'under' | 'cloth' | 'line'; closed: boolean; points: Array<[number, number]> }

export interface Preview {
  design: Design;
  wearable: boolean;
  summary: string;
  changes: Array<{ because: string; text: string; knob?: string }>;
  findings: Array<{ code: string; stop: boolean; text: string }>;
  height: number;
  sketch: Stroke[];
}

export interface Reading extends Preview {
  heard: string[];
  later: string[];
  unheard: string[];
  colour: string | null;
  cloth: string | null;
}

export type Call = <T>(name: string, args?: object) => Promise<T>;
