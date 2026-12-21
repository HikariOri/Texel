export function initExamples(signal: AbortSignal) {
  const catalog = document.querySelector<HTMLElement>('.tx-catalog');
  if (catalog) {
    const input = catalog.querySelector('input')!;
    const filter = () => {
      const query = input.value.trim().toLowerCase();
      for (const group of catalog.querySelectorAll('section')) {
        for (const row of group.querySelectorAll<HTMLElement>('.tx-category')) {
          const title = row.querySelector('h3 a')!.textContent!;
          for (const item of row.querySelectorAll<HTMLElement>('[data-example]')) {
            item.hidden = ![title, item.textContent, item.dataset.example].join(' ').toLowerCase().includes(query);
          }
          row.hidden = !row.querySelector('[data-example]:not([hidden])');
        }
        group.hidden = !group.querySelector('.tx-category:not([hidden])');
      }
      catalog.querySelector<HTMLElement>('[role=status]')!.hidden = !!catalog.querySelector('section:not([hidden])');
    };
    input.addEventListener('input', filter);
    window.addEventListener('pageshow', filter, {signal});
  }
  const controls = document.querySelector<HTMLElement>('.tx-example-controls');
  if (!controls) return;
  const select = controls.querySelector('select')!;
  select.addEventListener('change', () => {
    if (select.value) location.hash = select.value;
    select.value = '';
  });
  const toggle = controls.querySelector('input')!;
  const update = () => {
    for (const source of document.querySelectorAll<HTMLElement>('.tx-source')) source.hidden = toggle.checked;
  };
  toggle.addEventListener('change', update);
  update();
}
