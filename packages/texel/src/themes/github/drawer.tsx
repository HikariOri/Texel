import React from 'react';
import {
  ArchiveIcon, ChevronUpIcon, CodeIcon, FileDirectoryIcon, FileIcon, HomeIcon, LinkExternalIcon,
  MarkGithubIcon, PersonIcon, RepoIcon, RssIcon, SearchIcon, ShareAndroidIcon,
  StackIcon, TagIcon, XIcon,
} from '@primer/octicons-react';
import type { Icon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import { ui } from '../../ssg/ui-language.js';
import { githubAccount } from './profile-details.js';

export interface DrawerNavItem {
  label: string;
  toHtml: string;
  activeKey: string;
}

const drawerIcons: Record<string, Icon> = {
  home: HomeIcon,
  books: RepoIcon,
  blog: FileIcon,
  archives: ArchiveIcon,
  categories: FileDirectoryIcon,
  series: StackIcon,
  tags: TagIcon,
  syntax: CodeIcon,
  about: PersonIcon,
};

export function GitHubDrawer({
  env,
  currentHtmlPath,
  navItems,
  activeNav,
  tabPage,
  tabPaths,
  graphHref,
}: {
  env: PageRenderEnv;
  currentHtmlPath: string;
  navItems: readonly DrawerNavItem[];
  activeNav: string;
  tabPage: boolean;
  tabPaths: ReadonlySet<string>;
  graphHref?: string;
}) {
  const { config, router, i18n } = env;
  const account = githubAccount(env);
  const homeHref = router.relativeHref(currentHtmlPath, 'index.html');
  const avatarHref = env.avatarAssetRel ? router.assetHref(currentHtmlPath, env.avatarAssetRel) : undefined;
  const hasFeeds = Boolean(config.site.url && env.blog.dated.length > 0);

  const books = env.siteIr.works
    .filter((w) => w.kind === 'book' && !w.meta.draft)
    .map((w) => ({
      id: w.id,
      slug: w.slug,
      title: w.meta.title,
      kind: 'book' as const,
      href: router.relativeHref(currentHtmlPath, router.pagePath(w.id, 'index')),
    }));
  const posts = currentHtmlPath === 'index.html'
    ? env.blog.timeline.map((w) => ({
      id: w.id,
      slug: w.slug,
      title: w.meta.title,
      kind: 'blog' as const,
      href: router.relativeHref(currentHtmlPath, 'blog/' + w.slug + '/index.html'),
    }))
    : [];
  const works = [...books, ...posts];
  const hasWorks = books.length > 0 || env.blog.timeline.length > 0;

  return (
    <aside
      className="tx-gh-only tx-gh-drawer"
      role="dialog"
      aria-modal="true"
      aria-label="Navigation"
      hidden
    >
      <div className="tx-gh-drawer-head">
        <a className="tx-gh-drawer-logo" href={homeHref} aria-label={account}>
          <GitHubIcon icon={MarkGithubIcon} size={32} />
        </a>
        <button type="button" className="tx-gh-drawer-close" aria-label="Close menu">
          <GitHubIcon icon={XIcon} />
          <span className="tx-gh-drawer-tip" aria-hidden="true">Close menu</span>
        </button>
      </div>
      <div className="tx-gh-drawer-body">
        <nav aria-label="Global navigation">
          <ul className="tx-gh-drawer-list">
            {navItems.map((item) => {
              const Icon = drawerIcons[item.activeKey] ?? LinkExternalIcon;
              const isExternal = item.toHtml.startsWith('http://') || item.toHtml.startsWith('https://');
              const href = isExternal ? item.toHtml : router.relativeHref(currentHtmlPath, item.toHtml);
              const active = activeNav === item.activeKey || (tabPage && item.toHtml === currentHtmlPath);
              const label = item.activeKey === 'home'
                ? 'Home'
                : item.activeKey.startsWith('custom-')
                  ? item.label
                  : ui(i18n, item.activeKey);
              return (
                <li key={item.activeKey}>
                  <a
                    href={href}
                    data-drawer-path={item.toHtml}
                    data-tab-path={tabPage && tabPaths.has(item.toHtml) ? item.toHtml : undefined}
                    aria-current={active ? 'page' : undefined}
                    className={active ? 'is-active' : undefined}
                    target={isExternal ? '_blank' : undefined}
                    rel={isExternal ? 'noopener noreferrer' : undefined}
                  >
                    <GitHubIcon icon={Icon} />
                    <span>{label}</span>
                  </a>
                </li>
              );
            })}
          </ul>
          {(config.graph.enabled || hasFeeds) && (
            <>
              <hr className="tx-gh-drawer-sep" />
              <ul className="tx-gh-drawer-list">
                {config.graph.enabled && graphHref && (
                  <li>
                    <a
                      href={graphHref}
                      data-drawer-path="graph.html"
                      aria-current={currentHtmlPath === 'graph.html' ? 'page' : undefined}
                      className={currentHtmlPath === 'graph.html' ? 'is-active' : undefined}
                    >
                      <GitHubIcon icon={ShareAndroidIcon} />
                      <span>Knowledge Graph</span>
                    </a>
                  </li>
                )}
                {hasFeeds && (
                  <>
                    <li>
                      <a href={router.relativeHref(currentHtmlPath, 'rss.xml')}>
                        <GitHubIcon icon={RssIcon} />
                        <span>RSS</span>
                      </a>
                    </li>
                    <li>
                      <a href={router.relativeHref(currentHtmlPath, 'atom.xml')}>
                        <GitHubIcon icon={RssIcon} />
                        <span>Atom</span>
                      </a>
                    </li>
                  </>
                )}
              </ul>
            </>
          )}
          {hasWorks && (
            <>
              <hr className="tx-gh-drawer-sep" />
              <div className="tx-gh-drawer-section">
                <span>Top works</span>
                <button type="button" className="tx-gh-drawer-search" aria-label="Search for works" aria-expanded="false">
                  <span className="tx-gh-drawer-search-open" aria-hidden="true">
                    <GitHubIcon icon={SearchIcon} />
                  </span>
                  <span className="tx-gh-drawer-search-close" aria-hidden="true">
                    <GitHubIcon icon={ChevronUpIcon} />
                  </span>
                  <span className="tx-gh-drawer-tip" aria-hidden="true">Search for works</span>
                </button>
              </div>
              <div className="tx-gh-drawer-filter-wrap" hidden>
                <div className="tx-gh-drawer-filter-box">
                  <GitHubIcon icon={SearchIcon} />
                  <input
                    type="text"
                    className="tx-gh-drawer-filter"
                    placeholder="Search for works"
                    aria-label="Search for works"
                    autoComplete="off"
                  />
                </div>
              </div>
              <ul
                className="tx-gh-drawer-list tx-gh-drawer-works"
                data-drawer-account={account}
                data-drawer-avatar={avatarHref}
              >
                {works.map((work, index) => (
                  <li key={work.id} data-drawer-extra={index >= 5 ? '' : undefined} hidden={index >= 5}>
                    <a href={work.href} title={work.title}>
                      {avatarHref ? (
                        <img className="tx-gh-drawer-avatar" src={avatarHref} alt="" width={16} height={16} />
                      ) : (
                        <GitHubIcon icon={work.kind === 'book' ? RepoIcon : FileIcon} />
                      )}
                      <span>{account}/{work.slug}</span>
                    </a>
                  </li>
                ))}
              </ul>
              <button type="button" className="tx-gh-drawer-more" hidden={works.length <= 5}>Show more</button>
            </>
          )}
        </nav>
      </div>
    </aside>
  );
}
