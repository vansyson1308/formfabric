export type Design = { kind: string; neck?: string; opening?: boolean; stretch?: number } & Record<string, string | number | boolean | undefined>;

export interface Knob { id: string; label: string; low: string; high: string }

export interface Kind { id: string; label: string; knobs: Knob[]; necks: Array<{ id: string; label: string }>; design: Design }

export interface Colour { id: string; label: string }

export interface Project {
  design: Design | null;
  panels: number;
  /** Nobody has worked on the garment since the design was made. */
  untouched: boolean;
  cloth: string | null;
  colour: string | null;
}

export interface Options { kinds: Kind[]; colours: Colour[]; project: Project }

export interface Stroke { role: 'person' | 'under' | 'cloth' | 'line'; closed: boolean; points: Array<[number, number]> }

export interface Preview {
  design: Design;
  wearable: boolean;
  summary: string;
  changes: Array<{ because: string; text: string; knob?: string }>;
  findings: Array<{ code: string; stop: boolean; text: string }>;
  height: number;
  /** Whether a zip in the back is a choice for this garment. */
  may_zip: boolean;
  sketch: Stroke[];
}

export interface Reading extends Preview {
  heard: string[];
  later: string[];
  unheard: string[];
  colour: string | null;
  cloth: string | null;
  /** Sizes named in the sentence, in millimetres. */
  measures?: Record<string, number>;
}

export interface Printed { path: string; pages: number; changes: Array<{ text: string }>; cloth: Array<{ width_m: number; length_m: number }> }

export type Call = <T>(name: string, args?: object) => Promise<T>;
