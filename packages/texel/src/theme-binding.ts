import type { Definition, Schema } from './theme-api.js';
import type { ThemePreset } from './types.js';

// Shared across separately loaded ESM and jiti copies of the package.
export const binding = Symbol.for('texel.theme.v2');
export const collection = Symbol.for('texel.theme-set.v2');
export type Manifest = Definition<string,Schema>;
export interface Selection<Id extends string> {
  readonly id: Id;
  readonly [binding]: {readonly definition: Manifest | 'github' | 'folio' | 'preset'; readonly input: unknown};
}
type Choice = ThemePreset | Selection<string>;
export interface ThemeSet {
  readonly [collection]: true;
  readonly initial: Choice;
  readonly alternatives: readonly Choice[];
}

export function bind<Id extends string>(id: Id, definition: Manifest | 'github' | 'folio' | 'preset') {
  const configure = (input: unknown): Selection<Id> =>
    Object.freeze({id,[binding]:Object.freeze({definition,input:snapshot(input)})});
  return Object.freeze({...configure({}),configure});
}

export function group({initial,alternatives}: Omit<ThemeSet,typeof collection>): ThemeSet {
  return Object.freeze({[collection]:true as const,initial,alternatives:Object.freeze([...alternatives])});
}

export function plain(value: unknown): value is Record<string,unknown> {
  if (!value || typeof value !== 'object') return false;
  const proto = Object.getPrototypeOf(value);
  return proto === null || proto === Object.prototype;
}

const invalid = Symbol('invalid theme data');
// Snapshot without mutating user objects. Invalid data is reported with its theme ID at resolution.
function snapshot(value: unknown, seen = new Set<object>()): unknown {
  if (value === null || typeof value === 'string' || typeof value === 'boolean' || Number.isFinite(value)) return value;
  if ((!Array.isArray(value) && !plain(value)) || seen.has(value) || Object.getOwnPropertySymbols(value).length) return invalid;
  seen.add(value);
  const copy = Array.isArray(value) ? Array.from(value, v => snapshot(v,seen)) :
    Object.fromEntries(Object.entries(value).map(([k,v]) => [k,snapshot(v,seen)]));
  seen.delete(value);
  return Object.freeze(copy);
}

export function data(value: unknown, fail: () => never): object {
  const copy = snapshot(value);
  function check(v: unknown) {
    if (v === invalid) fail();
    if (v && typeof v === 'object') Object.values(v).forEach(check);
  }
  if (!plain(copy)) return fail();
  check(copy);
  return copy;
}
