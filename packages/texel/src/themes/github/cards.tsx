import React from 'react';
import { CalendarIcon, ClockIcon } from '@primer/octicons-react';
import { Clock3, FileText } from 'lucide-react';
import { RenderTitle } from '../../ssg/blocks.js';
import { GitHubIcon } from '../../ssg/github-icon.js';
import { ui } from '../../ssg/ui-language.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import { categoryColor } from './category-color.js';

// One article per post, including when another built-in layout needs a different count.
export function StoryCards({env,sharedCount}: {env:PageRenderEnv; sharedCount:number}) {
  const {router,blog:{timeline:posts},config:{theme:{github,switcher}}} = env;
  const count = github?.cards.count ?? sharedCount;
  const limit = switcher ? Math.max(sharedCount,count) : count;
  return <div>{posts.slice(0,limit).map((p,i) =>
    <article key={p.id} data-tx-part="card" data-gh-hidden={i >= count || undefined}
      data-gh-extra={switcher && i >= sharedCount || undefined}>
      <a href={router.pagePath(p.id,'blog')}>
        <FileText className="tx-repo-icon" size={16}/>
        {p.meta.cover_asset_id && <img src={'assets/'+p.meta.cover_asset_id} alt=""/>}
        <div>
          <h3>
            <span lang={p.meta.lang || undefined} data-gh-title={github ? p.meta.title : undefined}>
              <RenderTitle title={p.meta.title} inlines={p.meta.title_inlines} />
            </span>
            {github && <span className="tx-gh-only tx-gh-badge-slot"><span className="tx-gh-badge">Post</span></span>}
          </h3>
          {p.meta.summary && <p>
            {github?.cards.showCategory && p.options.categories.length > 0 && <span className="tx-gh-only tx-gh-path">{p.options.categories.join(' / ')}</span>}
            {p.meta.summary}
          </p>}
          <small>
            {github?.cards.showCategory && <b className="tx-gh-only tx-gh-category">
              <i aria-hidden="true" style={{backgroundColor:categoryColor(p.options.categories[0],github.categoryColors)}}/>
              {p.options.categories[0] || ui(env.i18n,'uncategorized')}
            </b>}
            <time>{github && p.meta.date && <GitHubIcon icon={CalendarIcon}/>}{p.meta.date}</time>
            {p.meta.tags.slice(0,2).map(tag=><span key={tag}>{tag}</span>)}
            {(switcher || !github || github.cards.showReadingTime) &&
              <em data-gh-hidden={github && !github.cards.showReadingTime || undefined}>
                {github?.cards.showReadingTime && <GitHubIcon icon={ClockIcon}/>}<Clock3 size={13}/>
                {ui(env.i18n,l=>l.tUi('minRead').replace('{n}',String(p.reading_minutes)))}
              </em>}
          </small>
        </div>
      </a>
    </article>)}</div>;
}
