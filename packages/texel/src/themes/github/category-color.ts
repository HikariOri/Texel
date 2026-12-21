// Keep the order and length stable: both determine the color of published categories.
const palette = [
  '#3178c6','#f34b7d','#da5b0b','#a371f7','#2da44e','#e3b341',
  '#58a6ff','#db61a2','#39c5cf','#8b5cf6','#3fb950','#f78166',
  '#0969da','#bf3989','#bf8700','#8250df','#1a7f37','#cf222e',
  '#00add8','#e34c26','#b07219','#8957e5','#238636','#d29922',
];

export function categoryColor(name = '', overrides: Record<string,string> = {}): string {
  const key = name.normalize('NFC').trim();
  if (!key) return '#8b949e';
  if (Object.hasOwn(overrides,key)) return overrides[key];
  let hash = 2166136261;
  for (const byte of Buffer.from(key,'utf8')) hash = Math.imul(hash ^ byte,16777619);
  return palette[(hash >>> 0) % palette.length];
}
