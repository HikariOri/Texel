import { autoUpdate, computePosition, flip, hide, offset, shift } from '@floating-ui/dom';
import { createElement } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { CalendarGrid, contributionTitle } from '../../../src/themes/github/calendar-grid';

// A site can go into a new year without a rebuild or any new posts.
function currentPanel(calendar:HTMLElement, year:string) {
  const existing = calendar.querySelector<HTMLInputElement>('input[value="'+year+'"]');
  if (existing) {
    existing.checked = true;
    return existing.parentElement!.nextElementSibling as HTMLElement;
  }
  const label = calendar.querySelector('label')!.cloneNode(true) as HTMLLabelElement;
  const input = label.querySelector('input')!;
  input.value = year;
  label.replaceChildren(input,year);
  const panel = calendar.querySelector('.tx-gh-year')!.cloneNode(true) as HTMLElement;
  panel.querySelector('.tx-gh-timeline')!.replaceChildren();
  panel.querySelector('.tx-gh-timeline-header h2')!.id = 'activity-'+year;
  const help = panel.querySelector('[popover]');
  if (help) {
    help.id = 'activity-help-'+year;
    panel.querySelector('[popovertarget]')!.setAttribute('popovertarget',help.id);
  }
  calendar.prepend(label,panel);
  input.checked = true;
  return panel;
}

function initCurrentYear(calendar:HTMLElement, signal:AbortSignal) {
  const today = new Date();
  const end = today.toISOString().slice(0,10);
  const year = end.slice(0,4);
  // Start on Sunday, with 52 complete weeks before the current partial week.
  today.setUTCDate(today.getUTCDate()-today.getUTCDay()-52*7);
  const start = today.toISOString().slice(0,10);
  const counts = new Map<string,number>();
  let rollingTotal = 0;
  let yearTotal = 0;
  for (const row of calendar.querySelectorAll<HTMLElement>('[data-activity-day]')) {
    const day = row.dataset.activityDay!;
    if (day>end || (day<start && !day.startsWith(year))) continue;
    counts.set(day,(counts.get(day) ?? 0)+1);
    if (day>=start) rollingTotal++;
    if (day.startsWith(year)) yearTotal++;
  }
  const panel = currentPanel(calendar,year);
  panel.dataset.startMonth = end.slice(0,7);
  const grid = panel.querySelector('.tx-gh-calendar');
  const root = grid && createRoot(grid);
  if (root) signal.addEventListener('abort',()=>root.unmount(),{once:true});

  function render(first:string,last:string,total:number,period:string) {
    panel.querySelector('h2')!.textContent = contributionTitle(total,period);
    if (!root) return;
    panel.querySelector('[data-range]')!.textContent = first+' to '+last;
    flushSync(()=>root.render(createElement(CalendarGrid,{key:period,start:first,end:last,counts})));
  }
  render(start,end,rollingTotal,'the last year');
  // The current radio already starts checked, so the first click need not fire change.
  panel.previousElementSibling!.querySelector('input')!.addEventListener('click',()=>{
    render(year+'-01-01',year+'-12-31',yearTotal,year);
  },{signal,once:true});
  return {panel,end};
}

function describeDay(date: string, count: number) {
  const day = Number(date.slice(-2));
  const suffix = day >= 11 && day <= 13 ? 'th' : (['th','st','nd','rd'][day % 10] ?? 'th');
  const month = new Date(date).toLocaleString('en-US', {month:'long', timeZone:'UTC'});
  const contributions = count === 1 ? '1 contribution' : (count || 'No')+' contributions';
  return contributions+' on '+month+' '+day+suffix+'.';
}

function previousMonth(month:string) {
  const date = new Date(month+'-01T00:00:00Z');
  date.setUTCMonth(date.getUTCMonth()-1);
  return date.toISOString().slice(0,7);
}

// Keep the static, unfiltered records so switching dates never loses a work.
function periodFor(month:string, source:HTMLElement|undefined, empty:string, day?:string, through?:string) {
  const period = source ? source.cloneNode(true) as HTMLElement : document.createElement('div');
  period.className = 'tx-gh-period';
  period.dataset.month = month;
  if (day || !source) {
    const heading = document.createElement('h3');
    heading.className = 'tx-gh-month';
    const label = document.createElement('span');
    const year = document.createElement('span');
    const date = new Date((day || month+'-01')+'T00:00:00Z');
    const name = date.toLocaleString('en-US',{month:'long',timeZone:'UTC'});
    year.textContent = month.slice(0,4);
    label.append(name+(day ? ' '+date.getUTCDate()+', ' : ' '),year);
    heading.append(label);
    period.querySelector('h3')?.remove();
    period.prepend(heading);
  }
  if (day || through) {
    for (const row of period.querySelectorAll<HTMLElement>('[data-activity-day]')) {
      const date = row.dataset.activityDay!;
      if ((day && date!==day) || (through && date>through)) row.remove();
    }
    for (const group of period.querySelectorAll('details')) {
      const count = group.querySelectorAll('[data-activity-day]').length;
      if (!count) {
        group.remove();
        continue;
      }
      const label = group.querySelector<HTMLElement>('[data-action]')!;
      const {action,noun} = label.dataset;
      label.textContent = action+' '+count+' '+noun+(count === 1 ? '' : 's');
    }
  }
  if (!period.querySelector('details')) {
    const message = document.createElement('p');
    message.className = 'tx-gh-empty';
    message.textContent = empty;
    period.append(message);
  }
  return period;
}

export function initGitHubActivity(signal:AbortSignal) {
  const calendar = document.querySelector<HTMLElement>('.tx-gh-activity');
  if (!calendar) return;
  const months = new Map(Array.from(calendar.querySelectorAll<HTMLElement>('[data-month]'),
    period=>[period.dataset.month!,period] as const));
  const oldest = [...months.keys()].sort()[0];
  const empty = calendar.dataset.empty!;
  const current = initCurrentYear(calendar,signal);
  for (const panel of calendar.querySelectorAll<HTMLElement>('.tx-gh-year')) {
    const timeline = panel.querySelector<HTMLElement>('.tx-gh-timeline')!;
    const more = panel.querySelector<HTMLButtonElement>('.tx-gh-more')!;
    const clear = panel.querySelector<HTMLButtonElement>('.tx-gh-clear')!;
    const year = panel.previousElementSibling!.querySelector('input')!;
    let lastMonth = panel.dataset.startMonth!;
    let selected:HTMLButtonElement | undefined;

    // A shorter timeline can clamp scrollY and move the clicked day or summary
    // away from the pointer. Reserve only the space the viewport still needs.
    function keepScrollPosition() {
      const remaining = document.documentElement.scrollHeight - innerHeight - scrollY;
      panel.style.minHeight = Math.max(0,panel.getBoundingClientRect().height - remaining)+'px';
    }

    function show(cell?:HTMLButtonElement) {
      if (cell) keepScrollPosition();
      else panel.style.removeProperty('min-height');
      selected?.setAttribute('aria-pressed','false');
      selected = cell;
      selected?.setAttribute('aria-pressed','true');
      const day = cell?.dataset.date;
      lastMonth = day?.slice(0,7) ?? panel.dataset.startMonth!;
      timeline.replaceChildren(periodFor(lastMonth,months.get(lastMonth),empty,day,
        panel===current.panel ? current.end : undefined));
      clear.hidden = !day;
      more.hidden = lastMonth <= oldest;
    }
    show();
    year.addEventListener('click',()=>show(),{signal});
    timeline.addEventListener('click',event=>{
      if (event.target instanceof Element && event.target.closest('details[open] > summary')) keepScrollPosition();
    },{signal});
    more.addEventListener('click',()=>{
      lastMonth = previousMonth(lastMonth);
      timeline.append(periodFor(lastMonth,months.get(lastMonth),empty));
      more.hidden = lastMonth <= oldest;
    },{signal});
    clear.addEventListener('click',()=>{
      selected?.focus({preventScroll:true});
      show();
    },{signal});

    // Delegate to the persistent wrapper when the current year replaces the rolling grid.
    const days = panel.querySelector<HTMLElement>('.tx-gh-calendar');
    if (!days) continue;
    // One tab stop per calendar. Vertical steps stay in the same week.
    const steps:Record<string,number> = {ArrowUp:-1,ArrowDown:1,ArrowLeft:-7,ArrowRight:7};
    days.addEventListener('focusin',event=>{
      if (!(event.target instanceof HTMLButtonElement)) return;
      days.querySelector<HTMLButtonElement>('[tabindex="0"]')!.tabIndex = -1;
      event.target.tabIndex = 0;
    },{signal});
    days.addEventListener('keydown',event=>{
      if (!(event.target instanceof HTMLButtonElement) || !steps[event.key]) return;
      event.preventDefault();
      const cells = Array.from(days.querySelectorAll('button'));
      cells[cells.indexOf(event.target)+steps[event.key]]?.focus();
    },{signal});
    days.addEventListener('click',event=>{
      if (event.target instanceof HTMLButtonElement) show(event.target === selected ? undefined : event.target);
    },{signal});
  }
  if (calendar.querySelector('.tx-gh-days')) initCalendarTooltip(calendar,signal);
}

function initCalendarTooltip(calendar:HTMLElement, signal:AbortSignal) {
  const tip = document.createElement('div');
  tip.className = 'tx-gh-day-tooltip';
  tip.id = 'tx-gh-day-tooltip';
  tip.setAttribute('role','tooltip');
  let active: HTMLElement | undefined;
  let stop: (()=>void) | undefined;
  function dismiss() {
    stop?.();
    stop = undefined;
    active?.removeAttribute('aria-describedby');
    active = undefined;
    tip.remove();
  }

  function show(event: Event) {
    const cell = event.target;
    if (!(cell instanceof HTMLElement) || !cell.dataset.date || cell === active) return;
    if (event instanceof PointerEvent && event.pointerType === 'touch') return;
    dismiss();
    active = cell;
    tip.textContent = describeDay(cell.dataset.date, Number(cell.dataset.count ?? 0));
    tip.style.visibility = 'hidden';
    document.body.append(tip);
    cell.setAttribute('aria-describedby',tip.id);
    stop = autoUpdate(cell,tip,()=>{
      void computePosition(cell,tip,{
        strategy:'fixed', placement:'top',
        middleware:[offset(4),flip({padding:8, crossAxis:false}),shift({padding:8}),hide()],
      }).then(({x,y,middlewareData})=>{
        if (active !== cell) return;
        tip.style.left = x+'px';
        tip.style.top = y+'px';
        tip.style.visibility = middlewareData.hide?.referenceHidden ? 'hidden' : 'visible';
      });
    });
  }

  calendar.addEventListener('pointerover',show,{signal});
  calendar.addEventListener('focusin',show,{signal});
  for (const name of ['pointerout','focusout','click','change']) {
    calendar.addEventListener(name,dismiss,{signal});
  }
  document.addEventListener('keydown',event=>{
    if (event.key === 'Escape') dismiss();
  },{signal});
  document.addEventListener('tx-theme-change',dismiss,{signal});
  signal.addEventListener('abort',dismiss,{once:true});
}
