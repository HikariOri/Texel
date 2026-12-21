export function initProfileClock(signal:AbortSignal) {
  const badge = document.querySelector<HTMLElement>('.tx-gh-status[data-expires]');
  if (badge) {
    const deadline = Date.parse(badge.dataset.expires!);
    let expiryTimer:number;
    const check = () => {
      const left = deadline-Date.now();
      badge.toggleAttribute('data-live',left>0);
      if (left>0) expiryTimer = window.setTimeout(check,Math.min(left,2147483647));
      else {
        badge.removeAttribute('tabindex');
        badge.removeAttribute('aria-describedby');
      }
    };
    check();
    signal.addEventListener('abort',()=>window.clearTimeout(expiryTimer),{once:true});
  }
  const clock = document.querySelector<HTMLTimeElement>('.tx-gh-facts time[data-profile-zone]');
  if (!clock) return;
  const timeZone = clock.dataset.profileZone!;
  let formatter:Intl.DateTimeFormat;
  try {
    formatter = new Intl.DateTimeFormat('en-GB',{
      timeZone, hour:'2-digit', minute:'2-digit', hourCycle:'h23', timeZoneName:'longOffset',
    });
  } catch {
    // Retain the static zone label in browsers without support for this zone.
    return;
  }
  const offset = document.createElement('span');
  let timer:number;
  const update = () => {
    const now = new Date();
    const parts = formatter.formatToParts(now);
    const zone = parts.find(part=>part.type==='timeZoneName')?.value.replace(/^GMT/,'') || '+00:00';
    const time = parts.filter(part=>part.type!=='timeZoneName').map(part=>part.value).join('').trim();
    offset.textContent = '(UTC '+zone+')';
    clock.dateTime = time;
    clock.replaceChildren(time+' ',offset);
    timer = window.setTimeout(update,60000-now.getTime()%60000);
  };
  update();
  signal.addEventListener('abort',()=>window.clearTimeout(timer),{once:true});
}
