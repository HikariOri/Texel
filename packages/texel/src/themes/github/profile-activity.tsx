import { githubUi } from '../../ssg/ui-language.js';
import React from 'react';
import { BookIcon, FileIcon, FoldIcon, PencilIcon, RepoPushIcon, UnfoldIcon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { WorkIrV3 } from '../../types.js';
import { categoryColor } from './category-color.js';
import { CalendarGrid, contributionTitle, months } from './calendar-grid.js';

const groups = [
  {kind:'blog', action:'Created', noun:'post'},
  {kind:'blog', action:'Updated', noun:'post'},
  {kind:'book', action:'Created', noun:'book'},
  {kind:'book', action:'Updated', noun:'book'},
] as const;
type Group = typeof groups[number];
type Contribution = {work:WorkIrV3; action:Group['action']; day:string};

function groupByDate(events:Contribution[], unit:'year'|'month'|'day') {
  const result = new Map<string,Contribution[]>();
  for (const event of events) {
    const key = event.day.slice(0,unit==='year' ? 4 : unit==='month' ? 7 : 10);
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

function contributions(works:WorkIrV3[]) {
  const events:Contribution[] = [];
  for (const work of works) {
    if (work.meta.draft) continue;
    const created = validDay(work.meta.date);
    const updated = validDay(work.meta.updated);
    if (created) events.push({work,action:'Created',day:created});
    if (updated && (!created || updated > created)) events.push({work,action:'Updated',day:updated});
  }
  return events.sort((a,b)=>a.day===b.day ? 0 : a.day>b.day ? -1 : 1);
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
          <span className="tx-gh-marker"><GitHubIcon icon={group.action==='Created' ? RepoPushIcon : PencilIcon}/></span>
          <span data-action={group.action} data-noun={group.noun}>
            {group.action} {entries.length} {group.noun}{entries.length===1 ? '' : 's'}
          </span>
          <GitHubIcon icon={FoldIcon}/><GitHubIcon icon={UnfoldIcon}/>
        </summary>
        {entries.map(({work,day})=>{
          const post = work.kind==='blog';
          const category = post ? work.options.categories[0] : work.meta.tags[0];
          return <div key={work.id} data-activity-day={day} className="tx-gh-entry">
            <span className="tx-gh-work">
              <GitHubIcon icon={post ? FileIcon : BookIcon}/>
              <a href={env.router.pagePath(work.id,post ? 'blog' : 'index')} lang={work.meta.lang || undefined}>{work.meta.title}</a>
            </span>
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
  const events = contributions(env.siteIr.works);
  if (!events.length) return null;
  const years = groupByDate(events,'year');
  const counts = new Map([...groupByDate(events,'day')].map(([day,items])=>[day,items.length]));
  const author = env.config.site.profile?.name || env.config.site.title;
  return <section className="tx-gh-activity tx-gh-only" data-empty={author+' had no activity during this period.'}>
    {[...years].map(([year,items],index)=>{
      const periods = groupByDate(items,'month');
      return <React.Fragment key={year}>
        <label><input type="radio" name="tx-gh-year" value={year} defaultChecked={!index}/>{year}</label>
        <div className="tx-gh-year" data-start-month={year+'-12'}>
          <h2>{contributionTitle(items.length,year)}</h2>
          {env.config.theme.github?.activity.showCalendar && <div className="tx-gh-chart">
            <div className="tx-gh-scroll">
              <div className="tx-gh-calendar">
                <CalendarGrid start={year+'-01-01'} end={year+'-12-31'} counts={counts}/>
              </div>
            </div>
            <div className="tx-gh-key">
              <button type="button" popoverTarget={'activity-help-'+year}>Learn how we count contributions</button>
              <div popover="auto" id={'activity-help-'+year}>
                Only public posts and books count from <span data-range>{year}-01-01 to {year}-12-31</span>.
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
