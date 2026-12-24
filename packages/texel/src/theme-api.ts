import type { ThemeExtension } from './theme.js';
import type { ColorScheme, ThemePreset } from './types.js';
import { bind, group, type Selection, type ThemeSet } from './theme-binding.js';

export type { Selection, ThemeSet };
export interface PostSummary {
  readonly id: string;
  readonly href: string;
  readonly title: string;
  readonly lang: string;
  readonly date: string | null;
  readonly summary: string | null;
  readonly categories: readonly string[];
  readonly tags: readonly string[];
  readonly readingMinutes: number;
}
export interface ThemeContent {
  readonly posts: readonly PostSummary[];
  readonly books: readonly { readonly id: string; readonly title: string; readonly href: string }[];
  categoryHref(path: readonly string[]): string | null;
}
export interface ThemeContext<O> {
  readonly options: Readonly<O>;
  readonly content: ThemeContent;
  readonly locale: string;
  readonly t: (key: string) => string;
  readonly asset: (name: string) => string;
}
export interface StylePlan {
  tokens?: Record<string,string>;
  darkTokens?: Record<string,string>;
  colorScheme?: ColorScheme;
  code?: {
    theme?: { light?: string; dark?: string };
    lineNumbers?: boolean;
  };
}
export type LayoutPlan = StylePlan & Pick<ThemeExtension,'slots'|'components'>;

// Structural Standard Schema v1. Authors own their validator and its dependencies.
type Result = {value: unknown; issues?: undefined} | {
  issues: readonly {message: string; path?: readonly (PropertyKey | {key: PropertyKey})[]}[];
};
export interface Schema {
  readonly '~standard': {
    readonly version: 1;
    readonly vendor: string;
    readonly types?: { readonly input: unknown; readonly output: unknown };
    readonly validate: (value: unknown) => Result | Promise<Result>;
  };
}
export type Input<S extends Schema> = NonNullable<S['~standard']['types']>['input'];
export type Output<S extends Schema> = NonNullable<S['~standard']['types']>['output'];
export type Definition<Id extends string, S extends Schema> = {
  readonly apiVersion: 2;
  readonly id: Id;
  readonly displayName: string;
  readonly schema: S;
  readonly stylesheet: URL;
  readonly assets?: Readonly<Record<string,URL>>;
  readonly messages?: Readonly<Record<string,Readonly<Record<string,string>>>>;
  readonly fallbackLocale?: string;
} & (
  | {kind:'skin'; render(ctx: ThemeContext<Output<S>>): StylePlan}
  | {kind:'layout'; render(ctx: ThemeContext<Output<S>>): LayoutPlan}
);
export type Theme<Id extends string, S extends Schema> = {
  readonly id: Id;
  configure(input: Input<S>): Selection<Id>;
} & ({} extends Input<S> ? Selection<Id> : unknown);

export function defineTheme<const Id extends string, S extends Schema>(definition: Definition<Id,S>): Theme<Id,S> {
  return bind(definition.id, definition) as Theme<Id,S>;
}
type Choice = ThemePreset | Selection<string>;
export function defineThemeSet(set: {initial: Choice; alternatives: readonly Choice[]}): ThemeSet {
  return group(set);
}
