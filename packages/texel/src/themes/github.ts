import { bind, type Selection } from '../theme-binding.js';

export interface GitHubOptions {
  categoryColors?: Record<string,string>;
  cards?: {count?:number; showCategory?:boolean; showReadingTime?:boolean};
  profile?: {showStatus?:boolean; showStats?:boolean};
  activity?: {enabled?:boolean; showCalendar?:boolean};
}
export type ResolvedGitHubOptions = {
  [K in keyof GitHubOptions]-?: Readonly<Required<NonNullable<GitHubOptions[K]>>>
};

const github: Selection<'github'> & {
  configure(options: GitHubOptions): Selection<'github'>;
} = bind('github','github');
export default github;
