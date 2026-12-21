import github from 'texel/themes/github';

export default github.configure({
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
  cards: { count: 6, showCategory: true, showReadingTime: true },
  profile: { showStatus: true, showStats: true },
  activity: { enabled: true, showCalendar: true },
});
