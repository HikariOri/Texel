import { bind, type Selection } from '../theme-binding.js';

export type GitHubStatus = {
  preset?: 'vacation'|'sick'|'home'|'focusing';
  emoji?: string;
  message?: string;
  busy?: boolean;
  expiresAt?: string;
  visibleTo?: 'everyone' | {organization:string};
};

export interface GitHubOptions {
  categoryColors?: Record<string,string>;
  cards?: {count?:number; showCategory?:boolean; showReadingTime?:boolean};
  profile?: {
    showStatus?:boolean; showStats?:boolean;
    username?:string; pronouns?:string; company?:string;
    timeZone?:string; website?:string; socialAccounts?:readonly string[];
    followers?:number; following?:number;
    status?:GitHubStatus;
  };
  activity?: {enabled?:boolean; showCalendar?:boolean};
}
export type ResolvedGitHubOptions = {
  [K in keyof GitHubOptions]-?: K extends 'profile'
    ? Readonly<GitHubOptions[K] & {showStatus:boolean; showStats:boolean}>
    : Readonly<Required<NonNullable<GitHubOptions[K]>>>
};

const github: Selection<'github'> & {
  configure(options: GitHubOptions): Selection<'github'>;
} = bind('github','github');
export default github;
