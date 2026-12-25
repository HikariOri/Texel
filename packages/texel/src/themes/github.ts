import { bind, type Selection } from '../theme-binding.js';
import type { ColorScheme } from '../types.js';

export type GitHubStatus = {
  preset?: 'vacation'|'sick'|'home'|'focusing';
  emoji?: string;
  message?: string;
  busy?: boolean;
  expiresAt?: string;
  visibleTo?: 'everyone' | {organization:string};
};

export interface GitHubOptions {
  colorScheme?: ColorScheme;
  lineNumbers?: boolean;
  categoryColors?: Record<string,string>;
  cards?: {count?:number; showCategory?:boolean; showReadingTime?:boolean};
  profile?: {
    showStatus?:boolean; showStats?:boolean;
    username?:string; pronouns?:string; company?:string;
    timeZone?:string; website?:string; socialAccounts?:readonly string[];
    status?:GitHubStatus;
  };
  activity?: {enabled?:boolean; showCalendar?:boolean};
  pagination?: boolean | {enabled?:boolean; pageSize?:number};
  posts?: {showReadingTime?:boolean; showWordCount?:boolean};
  books?: {showReadingTime?:boolean; showWordCount?:boolean};
}
export interface ResolvedGitHubOptions {
  readonly colorScheme: ColorScheme;
  readonly lineNumbers: boolean;
  readonly categoryColors: Readonly<Record<string,string>>;
  readonly cards: Readonly<Required<NonNullable<GitHubOptions['cards']>>>;
  readonly profile: Readonly<NonNullable<GitHubOptions['profile']> & {showStatus:boolean; showStats:boolean}>;
  readonly activity: Readonly<Required<NonNullable<GitHubOptions['activity']>>>;
  readonly pagination: Readonly<{enabled:boolean; pageSize:number}>;
  readonly posts: Readonly<{showReadingTime:boolean; showWordCount:boolean}>;
  readonly books: Readonly<{showReadingTime:boolean; showWordCount:boolean}>;
}

const github: Selection<'github'> & {
  configure(options: GitHubOptions): Selection<'github'>;
} = bind('github','github');
export default github;
