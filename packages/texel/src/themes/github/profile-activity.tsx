import { githubUi } from '../../ssg/ui-language.js';
import React from 'react';
import { BookIcon, FileAddedIcon, FileIcon, FoldIcon, PencilIcon, UnfoldIcon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { WorkIrV3 } from '../../types.js';
import { categoryColor } from './category-color.js';

const months = ['January','February','March','April','May','June','July','August','September','October','November','December'];
const groups = [
  {kind:'blog', action:'Created', noun:'post', icon:FileAddedIcon},
  {kind:'blog', action:'Updated', noun:'post', icon:PencilIcon},
  {kind:'book', action:'Created', noun:'book', icon:BookIcon},
  {kind:'book', action:'Updated', noun:'book', icon:PencilIcon},
] as const;
type Group = typeof groups[number];
type Contribution = {work:WorkIrV3; action:Group['action']; day:string};

function groupByDate(events:Contribution[], unit:'month'|'day') {
  const result = new Map<string,Contribution[]>();
  for (const event of events) {
    const key = unit === 'month' ? event.day.slice(0,7) : event.day;
    const bucket = result.get(key);
    if (bucket) bucket.push(event);
    else result.set(key,[event]);
  }
  return result;
}

function validDay(value?:string|null) {
  if (!value || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return;
  const date = new Date(value+'T00:00:00Z');
  if (Number.isFinite(date.valueOf()) && date.toISOString().slice(0,10) === value) return value;
}

function contributionDays(works:WorkIrV3[]) {
  const events:Contribution[] = [];
  for (const work of works) {
    if (work.meta.draft) continue;
    const created = validDay(work.meta.date);
    const updated = validDay(work.meta.updated);
    if (created) events.push({work,action:'Created',day:created});
    if (updated && (!created || updated > created)) events.push({work,action:'Updated',day:updated});
  }
  return groupByDate(events,'day');
}

function MonthActivity({month,events,env}:{
  month:string; events:Contribution[]; env:PageRenderEnv;
}) {
  const name = months[Number(month.slice(5))-1];
  return <div className="tx-gh-period" data-month={month}>
    <h3 className="tx-gh-month"><span>{name} <span>{month.slice(0,4)}</span></span></h3>
    {groups.map(group=>{
      const entries = events.filter(e=>e.work.kind===group.kind && e.action===group.action);
      if (!entries.length) return null;
      return <details className="tx-gh-event" key={group.action+group.noun} open>
        <summary>
          <span className="tx-gh-marker"><GitHubIcon icon={group.icon}/></span>
          <span data-action={group.action} data-noun={group.noun}>
            {group.action} {entries.length} {group.noun}{entries.length===1 ? '' : 's'}
          </span>
          <GitHubIcon icon={FoldIcon}/><GitHubIcon icon={UnfoldIcon}/>
        </summary>
        {entries.map(({work,day})=>{
          const post = work.kind==='blog';
          const category = post ? work.options.categories[0] : work.meta.tags[0];
          return <div key={work.id} data-activity-day={day} className="tx-gh-entry">
            <GitHubIcon icon={post ? FileIcon : BookIcon}/>
            <a href={env.router.pagePath(work.id,post ? 'blog' : 'index')} lang={work.meta.lang || undefined}>{work.meta.title}</a>
            {category && <span className="tx-gh-topic">
              <i aria-hidden="true" style={{backgroundColor:categoryColor(category,env.config.theme.github?.categoryColors)}}/>{category}
            </span>}
            <time dateTime={day}>{name.slice(0,3)} {Number(day.slice(8))}</time>
          </div>;
        })}
      </details>;
    })}
  </div>;
}

export function ProfileActivity({env}: {env: PageRenderEnv}) {
  const {tUi} = githubUi;
  const days = contributionDays(env.siteIr.works);
  const datesByRecency = [...days.keys()].sort().reverse();
  if (!datesByRecency.length) return null;
  const years = [...new Set(datesByRecency.map(day=>day.slice(0,4)))];
  const author = env.config.site.profile?.name || env.config.site.title;
  return <section className="tx-gh-activity tx-gh-only" data-empty={author+' had no activity during this period.'}>
    {years.map((year,index)=>{
      const latest = index===0;
      const end = new Date((latest ? datesByRecency[0] : year+'-12-31')+'T00:00:00Z');
      const start = new Date(end);
      if (latest) start.setUTCDate(start.getUTCDate()-364);
      else start.setUTCMonth(0,1);
      const cells = [];
      const events: Contribution[] = [];
      const weeks: number[] = [];
      for (const date = new Date(end); date>=start; date.setUTCDate(date.getUTCDate()-1)) {
        const day = date.toISOString().slice(0,10);
        const contributions = days.get(day);
        if (contributions) events.push(...contributions);
        if (!env.config.theme.github?.activity.showCalendar) continue;
        if (+date===+start || date.getUTCDay()===0) weeks.push(date.getUTCMonth());
        const count = contributions?.length ?? 0;
        cells.push(<button key={day} type="button" data-date={day} tabIndex={+date===+end ? 0 : -1}
          data-count={count} data-level={count ? Math.min(count,4) : undefined} aria-pressed="false"
          aria-label={day+' · '+count+(count === 1 ? ' contribution' : ' contributions')}/>);
      }
      cells.reverse();
      weeks.reverse();
      // The rolling calendar may overlap the previous year. Store each month only once.
      const periods = groupByDate(events.filter(event=>event.day.startsWith(year)),'month');
      return <React.Fragment key={year}>
        <label><input type="radio" name="tx-gh-year" defaultChecked={!index}/>{year}</label>
        <div className="tx-gh-year" data-start-month={end.toISOString().slice(0,7)}>
          <h2>{events.length} {events.length === 1 ? 'contribution' : 'contributions'} in {latest ? 'the last year' : year}</h2>
          {env.config.theme.github?.activity.showCalendar && <div className="tx-gh-chart">
            <div className="tx-gh-scroll">
              <div className="tx-gh-calendar">
                <div className="tx-gh-months">{weeks.map((month,i)=>
                  weeks[i-1]!==month && weeks[i+1]===month ?
                    <span key={i}>{months[month].slice(0,3)}</span> : <i key={i}/>)}</div>
                <div className="tx-gh-weekdays"><span>Mon</span><span>Wed</span><span>Fri</span></div>
                <div className="tx-gh-days" data-offset={start.getUTCDay()}>{cells}</div>
              </div>
            </div>
            <div className="tx-gh-key">
              <button type="button" popoverTarget={'activity-help-'+year}>Learn how we count contributions</button>
              <div popover="auto" id={'activity-help-'+year}>
                Only public posts and books count from {start.toISOString().slice(0,10)} to {end.toISOString().slice(0,10)}.
                Creation and the latest update each count once, or once total on the same day.
                Shades indicate 0, 1, 2, 3, or 4+ contributions per day.
              </div>
              <span>{tUi('less')}<i/><i data-level="1"/><i data-level="2"/><i data-level="3"/><i data-level="4"/>{tUi('moreActivity')}</span>
            </div>
          </div>}
          <div className="tx-gh-timeline-header">
            <h2 id={'activity-'+year}>{tUi('activity')}</h2>
            <button type="button" className="tx-gh-clear" hidden>Clear filter</button>
          </div>
          <div className="tx-gh-timeline" aria-live="polite">
            {[...periods].map(([month,items])=>
              <MonthActivity key={month} month={month} events={items} env={env}/>)}
          </div>
          <button type="button" className="tx-gh-more" hidden>Show more activity</button>
        </div>
      </React.Fragment>;
    })}
  </section>;
}
