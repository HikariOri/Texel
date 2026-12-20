import { githubUi } from './ui-language.js';
import React from 'react';
import { BookIcon, FileIcon, RepoIcon, TriangleDownIcon } from '@primer/octicons-react';
import { GitHubIcon } from './github-icon.js';
import type { PageRenderEnv } from './pages.js';

const months = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];

const axes = [
  {dx:0, dy:-1, x:155, y:13, label:'Jan–Mar'},
  {dx:1, dy:0, x:280, y:129, label:'Apr–Jun'},
  {dx:0, dy:1, x:155, y:241, label:'Jul–Sep'},
  {dx:-1, dy:0, x:30, y:129, label:'Oct–Dec'},
];

function Quarters({values,label}: {values:number[]; label:string}) {
  const total = values.reduce((sum,n)=>sum+n,0);
  const scale = 90 / Math.max(...values);
  const points = axes.map(({dx,dy},i)=>[155+dx*scale*values[i],131+dy*scale*values[i]]);
  return <svg className="tx-gh-quarters" role="img" viewBox="0 0 310 261"
    aria-label={label+' · '+values.map((v,i)=>'Q'+(i+1)+' '+v).join(', ')}>
    <polygon points={points.map(p=>p.join(',')).join(' ')} strokeWidth="7" strokeLinejoin="round" opacity=".5"/>
    <path d="M63 131H247 M155 39V223" stroke="currentColor" strokeWidth="2"/>
    {points.map(([x,y],i)=><g key={i}>
      <title>{`Q${i+1} · ${values[i]} ${values[i]===1 ? 'post' : 'posts'}`}</title>
      {values[i]>0 && <circle cx={x} cy={y} r="3" stroke="currentColor" strokeWidth="2" fill="white"/>}
      <text x={axes[i].x} y={axes[i].y} textAnchor="middle" fill="var(--tx-muted)">
        <tspan className="tx-gh-percent">{Math.round(100*values[i]/total)}%</tspan>
        <tspan x={axes[i].x} dy="16">{axes[i].label}</tspan>
      </text>
    </g>)}
  </svg>;
}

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
      const quarters = [0,0,0,0];
      const cells = [];
      const dates: string[] = [];
      const weeks: number[] = [];
      for (const date = new Date(start); date<=end; date.setUTCDate(date.getUTCDate()+1)) {
        if (!cells.length || date.getUTCDay()===0) weeks.push(date.getUTCMonth());
        const day = date.toISOString().slice(0,10);
        const posts = days.get(day);
        if (posts) {
          dates.push(day);
          quarters[Math.floor(date.getUTCMonth()/3)] += posts.length;
        }
        cells.push(posts ? <a key={day} href={'#'+anchor(day)} data-level={Math.min(posts.length,4)}
          title={day+' · '+posts.map(p=>p.meta.title).join(' / ')} aria-label={day+' · '+posts.length+' '+tUi('blog')}/> :
          <i key={day} title={day}/>);
      }
      dates.reverse();
      const posts = dates.flatMap(day=>days.get(day)!);
      const count = posts.length;
      const recent = posts.slice(0,3);
      const more = count-recent.length;
      return <React.Fragment key={year}>
        <label><input type="radio" name="tx-gh-year" defaultChecked={!index}/>{year}</label>
        <div className="tx-gh-year">
          <div className="tx-gh-heading">
            <h2>{count} {count === 1 ? 'post' : 'posts'} in {latest ? 'the last year' : year}</h2>
            <button type="button" popoverTarget={'activity-settings-'+year}>
              Activity settings <GitHubIcon icon={TriangleDownIcon}/>
            </button>
            <div popover="auto" id={'activity-settings-'+year}>
              <label><input type="checkbox" defaultChecked/> Show activity overview</label>
            </div>
          </div>
          <div className="tx-gh-chart">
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
          </div>
          <div className="tx-gh-summary">
            <a className="tx-gh-site" href="blog/index.html">
              {env.logoAssetRel ? <img src={router.assetHref('index.html',env.logoAssetRel)} alt="" width="24" height="24"/> :
                <GitHubIcon icon={BookIcon}/>}
              {env.config.site.title}
            </a>
            <div>
              <h3>Activity overview</h3>
              <p><GitHubIcon icon={RepoIcon}/>Published {recent.map((post,i)=>
                <React.Fragment key={post.id}>
                  {i>0 && (!more && i===recent.length-1 ? ' and ' : ', ')}
                  <a href={router.pagePath(post.id,'blog')} title={post.meta.title}>{post.meta.title}</a>
                </React.Fragment>)}
                {more>0 && <> and <a href={'#activity-'+year}>{more} other {more===1 ? 'post' : 'posts'}</a></>}
                {' '}on {dates.length} active {dates.length===1 ? 'day' : 'days'}.
              </p>
            </div>
            <div className="tx-gh-plot"><Quarters values={quarters} label={tUi('quarters')}/></div>
          </div>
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
