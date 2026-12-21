import github from 'texel/themes/github';

export default github.configure({
  categoryColors: { 数学: '#3178c6', 图形学: '#f34b7d' },
  cards: { count: 6, showCategory: true, showReadingTime: true },
  profile: {
    showStatus: true, showStats: true,
    username: 'HikariOri',
    status: { preset: 'home', busy: true },
    followers: 10, following: 14,
    timeZone: '-12:00',
    website: 'https://hikariori.github.io/',
    socialAccounts: ['https://x.com/lemon20772', 'https://www.instagram.com/yaojie963/'],
  },
  activity: { enabled: true, showCalendar: true },
});
