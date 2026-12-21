import { githubUi } from '../../ssg/ui-language.js';
import React from 'react';
import { FileIcon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';

const months = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];

export function ProfileActivity({env}: {env: PageRenderEnv}) {
  const {blog:{timeline}, router} = env;
  const {tUi} = githubUi;
  const days = new Map<string,typeof timeline>();
  for (const post of timeline) {
    const day = post.meta.date?.slice(0,10);
    if (!day || !/^\d{4}-\d{2}-\d{2}$/.test(day)) continue;
    const date = new Date(day+'T00:00:00Z');
    if (!Number.isFinite(date.valueOf()) || date.toISOString().slice(0,10)!==day) continue;
    const posts = days.get(day) ?? [];
    posts.push(post);
    days.set(day,posts);
  }
  const datesByRecency = [...days.keys()].sort().reverse();
  if (!datesByRecency.length) return null;
  const years = [...new Set(datesByRecency.map(day=>day.slice(0,4)))];
  return <section className="tx-gh-activity tx-gh-only">
    {years.map((year,index)=>{
      const latest = index===0;
      const end = new Date((latest ? datesByRecency[0] : year+'-12-31')+'T00:00:00Z');
      const start = new Date(end);
      if (latest) start.setUTCDate(start.getUTCDate()-364);
      else start.setUTCMonth(0,1);
      // The most recent window can overlap the previous calendar year.
      const anchor = (day:string) => (day.startsWith(year) ? 'posts-' : 'recent-posts-')+day;
      let count = 0;
      const cells = [];
      const dates: string[] = [];
      const weeks: number[] = [];
      for (const date = new Date(start); date<=end; date.setUTCDate(date.getUTCDate()+1)) {
        if (!cells.length || date.getUTCDay()===0) weeks.push(date.getUTCMonth());
        const day = date.toISOString().slice(0,10);
        const posts = days.get(day);
        if (posts) {
          dates.push(day);
          count += posts.length;
        }
        cells.push(posts ? <a key={day} href={'#'+anchor(day)} data-level={Math.min(posts.length,4)}
          title={day+' · '+posts.map(p=>p.meta.title).join(' / ')} aria-label={day+' · '+posts.length+' '+tUi('blog')}/> :
          <i key={day} title={day}/>);
      }
      dates.reverse();
      return <React.Fragment key={year}>
        <label><input type="radio" name="tx-gh-year" defaultChecked={!index}/>{year}</label>
        <div className="tx-gh-year">
          <h2>{count} {count === 1 ? 'post' : 'posts'} in {latest ? 'the last year' : year}</h2>
          {env.config.theme.github?.activity.showCalendar && <div className="tx-gh-chart">
            <div className="tx-gh-scroll">
              <div className="tx-gh-calendar">
                <div className="tx-gh-months">{weeks.map((month,i)=>
                  weeks[i-1]!==month && weeks[i+1]===month ?
                    <span key={i}>{months[month]}</span> : <i key={i}/>)}</div>
                <div className="tx-gh-weekdays"><span>Mon</span><span>Wed</span><span>Fri</span></div>
                <div className="tx-gh-days" data-offset={start.getUTCDay()}>{cells}</div>
              </div>
            </div>
            <div className="tx-gh-key">
              <button type="button" popoverTarget={'activity-help-'+year}>Learn how we count posts</button>
              <div popover="auto" id={'activity-help-'+year}>
                Only public posts from {start.toISOString().slice(0,10)} to {end.toISOString().slice(0,10)} count.
                Each square represents one day. The five shades indicate 0, 1, 2, 3, or 4+ posts.
              </div>
              <span>{tUi('less')}<i/><i data-level="1"/><i data-level="2"/><i data-level="3"/><i data-level="4"/>{tUi('moreActivity')}</span>
            </div>
          </div>}
          <h2 id={'activity-'+year}>{tUi('activity')}</h2>
          {dates.map((day,i)=><React.Fragment key={day}>
            {day.slice(0,7)!==dates[i-1]?.slice(0,7) && <h3 className="tx-gh-month">{months[Number(day.slice(5,7))-1]} {day.slice(0,4)}</h3>}
            <div className="tx-gh-event" id={anchor(day)}>
              <GitHubIcon icon={FileIcon}/><time>{day}</time>
              {days.get(day)!.map(p=><a key={p.id} href={router.pagePath(p.id,'blog')}>{p.meta.title}</a>)}
            </div>
          </React.Fragment>)}
        </div>
      </React.Fragment>;
    })}
  </section>;
}
