import React from 'react';
import { ClockIcon, LinkIcon, LocationIcon, OrganizationIcon, PeopleIcon, SmileyIcon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { ResolvedGitHubOptions } from '../github.js';

type Profile = ResolvedGitHubOptions['profile'];

export function githubAccount({config}:PageRenderEnv) {
  return config.theme.github?.profile.username ?? config.site.title;
}

export function ProfileStatus({profile,href}:{profile:Profile;href?:string}) {
  const {emoji,message,busy,expiresAt} = profile.status ?? {};
  const glyph = emoji || (message ? '💭' : undefined);
  const Tag = href ? 'a' : 'span';
  return <Tag className="tx-gh-only tx-gh-status" href={href} aria-label={href ? 'GitHub' : undefined}
    aria-describedby={message ? 'tx-gh-status-message' : undefined}
    tabIndex={!href && message ? 0 : undefined} data-busy={glyph && busy || undefined}
    data-expires={glyph ? expiresAt : undefined}>
    {glyph && <span className="tx-gh-status-icon">{glyph}</span>}
    {message && <span id="tx-gh-status-message" className="tx-gh-status-text">{message}</span>}
    {(!glyph || expiresAt) && <GitHubIcon icon={SmileyIcon}/>}
  </Tag>;
}

export function ProfileFollows({profile}:{profile:Profile}) {
  const {username,followers,following} = profile;
  function count(value:number, tab:'followers'|'following') {
    const label = tab==='followers' && value===1 ? 'follower' : tab;
    const content = <><b>{value}</b> {label}</>;
    return username ? <a href={'https://github.com/'+username+'?tab='+tab}>{content}</a> : <span>{content}</span>;
  }
  return <div className="tx-gh-only tx-gh-follow">
    <GitHubIcon icon={PeopleIcon}/>{' '}
    {followers!==undefined && count(followers,'followers')}
    {followers!==undefined && following!==undefined && ' · '}
    {following!==undefined && count(following,'following')}
  </div>;
}

function SocialAccount({href}:{href:string}) {
  const url = new URL(href);
  const host = url.hostname.replace(/^www\./,'');
  const handle = url.pathname.match(/^\/([A-Za-z0-9_.]+)\/?$/)?.[1];
  const x = handle && (host==='x.com' || host==='twitter.com');
  const instagram = handle && host==='instagram.com';
  return <li>
    {x ? <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" fill="none" stroke="currentColor">
      <path d="M2 1.5h3.5l8.5 13h-3.5zM2 14.5l5-5.8M9 6.5l4.5-5"/>
    </svg> : instagram ? <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true" fill="currentColor">
      <path fillRule="evenodd" d="M4.67 0h6.66A4.67 4.67 0 0 1 16 4.67v6.66A4.67 4.67 0 0 1 11.33 16H4.67A4.67 4.67 0 0 1 0 11.33V4.67A4.67 4.67 0 0 1 4.67 0ZM4 8a4 4 0 1 0 8 0 4 4 0 1 0-8 0Zm1.333 0a2.667 2.667 0 1 0 5.334 0 2.667 2.667 0 1 0-5.334 0ZM12 3.333a.667.667 0 1 0 1.334 0 .667.667 0 1 0-1.334 0Z"/>
    </svg> : <GitHubIcon icon={LinkIcon}/>}
    <a href={href} rel="me noopener noreferrer" aria-label={x ? 'X @'+handle : instagram ? 'Instagram '+handle : undefined}>
      {x ? '@'+handle : instagram ? handle : href}
    </a>
  </li>;
}

export function ProfileFacts({profile,location}:{profile:Profile;location?:string}) {
  const {company,timeZone,website,socialAccounts} = profile;
  if (!company && !location && !timeZone && !website && !socialAccounts?.length) return null;
  return <ul className="tx-gh-only tx-gh-facts">
    {company && <li><GitHubIcon icon={OrganizationIcon}/><span>{company}</span></li>}
    {location && <li><GitHubIcon icon={LocationIcon}/><span>{location}</span></li>}
    {timeZone && <li><GitHubIcon icon={ClockIcon}/><time data-profile-zone={timeZone}>
      {/^[+-]/.test(timeZone) ? 'UTC '+timeZone : timeZone}
    </time></li>}
    {website && <li><GitHubIcon icon={LinkIcon}/><a href={website} rel="me noopener noreferrer">{website}</a></li>}
    {socialAccounts?.map((href,i)=><SocialAccount key={i} href={href}/>)}
  </ul>;
}
