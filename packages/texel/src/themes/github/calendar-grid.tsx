export const months = ['January','February','March','April','May','June','July','August','September','October','November','December'];

export function contributionTitle(count:number, period:string) {
  return count+' contribution'+(count===1 ? '' : 's')+' in '+period;
}

// Shared by the static year archive and the browser's rolling window.
export function CalendarGrid({start,end,counts}:{
  start:string; end:string; counts:ReadonlyMap<string,number>;
}) {
  const date = new Date(start);
  const offset = date.getUTCDay();
  const last = Date.parse(end);
  const cells = [];
  const weeks:number[] = [];
  for (; +date<=last; date.setUTCDate(date.getUTCDate()+1)) {
    if (!cells.length || date.getUTCDay()===0) weeks.push(date.getUTCMonth());
    const day = date.toISOString().slice(0,10);
    const count = counts.get(day) ?? 0;
    cells.push(<button key={day} type="button" data-date={day} tabIndex={day===end ? 0 : -1}
      data-count={count} data-level={count ? Math.min(count,4) : undefined} aria-pressed="false"
      aria-label={day+' · '+count+(count === 1 ? ' contribution' : ' contributions')}/>);
  }
  return <>
    <div className="tx-gh-months">{weeks.map((month,i)=>
      weeks[i-1]!==month && weeks[i+1]===month ?
        <span key={i}>{months[month].slice(0,3)}</span> : <i key={i}/>)}</div>
    <div className="tx-gh-weekdays"><span>Mon</span><span>Wed</span><span>Fri</span></div>
    <div className="tx-gh-days" data-offset={offset}>{cells}</div>
  </>;
}
