import { githubUi } from './ui-language.js';
import React from 'react';
import { BookOpen, CalendarDays, FileText } from 'lucide-react';
import type { PageRenderEnv } from './pages.js';

const months = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];

function Quarters({values,label}: {values:number[]; label:string}) {
  const scale = 84 / Math.max(1,...values);
  const axes = [[0,-1],[1,0],[0,1],[-1,0]];
  const points = axes.map(([x,y],i)=>[150+x*scale*values[i],120+y*scale*values[i]]);
  return <svg className="tx-gh-quarters" role="img" viewBox="0 0 300 240"
    aria-label={label+' · '+values.map((v,i)=>'Q'+(i+1)+' '+v).join(', ')}>
    <path d="M66 120H234 M150 36V204" stroke="currentColor" strokeWidth="1.5"/>
    <polygon points={points.map(p=>p.join(',')).join(' ')} fill="currentColor" fillOpacity=".2" stroke="currentColor"/>
    {points.map(([x,y],i)=><g key={i}>
      <circle cx={x} cy={y} r="3" stroke="currentColor" fill="var(--tx-bg)"/>
      <text x={150+axes[i][0]*116} y={124+axes[i][1]*104} textAnchor="middle" fill="var(--tx-muted)">Q{i+1} · {values[i]}</text>
    </g>)}
  </svg>;
}

export function ProfileActivity({env}: {env: PageRenderEnv}) {
  const {blog:{timeline}, router} = env;
  const {tUi} = githubUi;
  const years = new Map<string,Map<string,typeof timeline>>();
  for (const post of timeline) {
    const day = post.meta.date?.slice(0,10);
    if (!day || !/^\d{4}-\d{2}-\d{2}$/.test(day)) continue;
    const date = new Date(day+'T00:00:00Z');
    if (!Number.isFinite(date.valueOf()) || date.toISOString().slice(0,10)!==day) continue;
    const year = day.slice(0,4);
    const days = years.get(year) ?? new Map<string,typeof timeline>();
    years.set(year,days);
    const posts = days.get(day) ?? [];
    posts.push(post);
    days.set(day,posts);
  }
  if (!years.size) return null;
  return <section className="tx-gh-activity tx-gh-only">
    {[...years.keys()].sort().reverse().map((year,index)=>{
      const days = years.get(year)!;
      const start = new Date(year+'-01-01T00:00:00Z');
      const quarters = [0,0,0,0];
      const cells = [];
      for (const date = new Date(start); date.getUTCFullYear()===start.getUTCFullYear(); date.setUTCDate(date.getUTCDate()+1)) {
        const day = date.toISOString().slice(0,10);
        const posts = days.get(day);
        if (posts) quarters[Math.floor(date.getUTCMonth()/3)] += posts.length;
        cells.push(posts ? <a key={day} href={'#posts-'+day} data-level={Math.min(posts.length,4)}
          title={day+' · '+posts.map(p=>p.meta.title).join(' / ')} aria-label={day+' · '+posts.length+' '+tUi('blog')}/> :
          <i key={day} title={day}/>);
      }
      const dates = [...days.keys()].sort().reverse();
      const count = quarters.reduce((sum,n)=>sum+n,0);
      return <React.Fragment key={year}>
        <label><input type="radio" name="tx-gh-year" defaultChecked={!index}/>{year}</label>
        <div className="tx-gh-year">
          <h2>{tUi('activity')} · {count} {count === 1 ? 'post' : 'posts'} in {year}</h2>
          <div className="tx-gh-chart">
            <div className="tx-gh-calendar">
              <div className="tx-gh-months">{months.map(month=><span key={month}>{month}</span>)}</div>
              <div className="tx-gh-weekdays"><span>Mon</span><span>Wed</span><span>Fri</span></div>
              <div className="tx-gh-days" data-offset={start.getUTCDay()}>{cells}</div>
            </div>
            <div className="tx-gh-key"><a href="blog/archives/index.html">{tUi('archives')}</a>{tUi('less')}<i/><i data-level="1"/><i data-level="2"/><i data-level="3"/><i data-level="4"/>{tUi('moreActivity')}</div>
          </div>
          <div className="tx-gh-summary">
            <a className="tx-gh-site" href="blog/index.html"><BookOpen size={16}/>{env.config.site.title}</a>
            <div>
              <strong>{tUi('quarters')}</strong>
              <a href="blog/index.html"><BookOpen size={16}/>{tUi('blog')} · {count}</a>
              <a href="blog/archives/index.html"><CalendarDays size={16}/>{tUi('activeDays')} · {days.size}</a>
            </div>
            <Quarters values={quarters} label={tUi('quarters')}/>
          </div>
          <h2>{tUi('archives')}</h2>
          {dates.map((day,i)=><React.Fragment key={day}>
            {day.slice(0,7)!==dates[i-1]?.slice(0,7) && <h3 className="tx-gh-month">{months[Number(day.slice(5,7))-1]} {year}</h3>}
            <div className="tx-gh-event" id={'posts-'+day}>
            <FileText size={16}/><time>{day}</time>
            {days.get(day)!.map(p=><a key={p.id} href={router.pagePath(p.id,'blog')}>{p.meta.title}</a>)}
            </div>
          </React.Fragment>)}
        </div>
      </React.Fragment>;
    })}
  </section>;
}
