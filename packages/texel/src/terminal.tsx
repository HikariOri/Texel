import { Box, Text, render, useInput, useWindowSize, type Instance } from 'ink';
import { useEffect, useState, type ReactNode } from 'react';

let app: Instance | undefined;

// Keep one raw input owner across menu, prompt and task transitions on Windows.
function Session({ children }: { children: ReactNode }) {
  useInput((input, key) => {
    if (key.ctrl && input === 'c') process.exitCode = 130;
  });
  return <>{children}</>;
}

export function display(content: ReactNode) {
  const view = <Session>{content}</Session>;
  if (app) app.rerender(view);
  else app = render(view, {
    stdout: process.stderr, stderr: process.stderr, interactive: true,
    incrementalRendering: true, exitOnCtrlC: false, kittyKeyboard: { mode: 'disabled' },
  });
}

export async function closeScreen() {
  if (!app) return;
  app.unmount();
  await app.waitUntilExit();
  app = undefined;
}

function Prompt({ label, done }: { label: string; done: (value?: string) => void }) {
  const [line, setLine] = useState('');
  const [cursor, setCursor] = useState(0);
  const chars = Array.from(line);
  useInput((input, key) => {
    if (key.escape || (key.ctrl && ['c','d'].includes(input))) return done();
    if (key.return) return done(line);
    if (key.leftArrow) return setCursor(Math.max(0, cursor - 1));
    if (key.rightArrow) return setCursor(Math.min(chars.length, cursor + 1));
    if (key.backspace && cursor > 0) {
      chars.splice(cursor - 1, 1);
      setCursor(cursor - 1);
    } else if (key.delete) chars.splice(cursor, 1);
    else if (!key.ctrl && input && !/[\x00-\x1f\x7f-\x9f]/.test(input)) {
      setLine(chars.slice(0, cursor).join('') + input + chars.slice(cursor).join(''));
      return setCursor(cursor + Array.from(input).length);
    }
    setLine(chars.join(''));
  });
  return <Text>{label} › {chars.slice(0,cursor).join('')}<Text inverse>{chars[cursor] ?? ' '}</Text>{chars.slice(cursor + 1).join('')}</Text>;
}

export async function ask(label: string) {
  const value = await new Promise<string | undefined>(done => display(<Prompt label={label} done={done} />));
  display(null);
  return value;
}

export function Progress({ label }: { label: string }) {
  const [frame, setFrame] = useState(0);
  useEffect(() => {
    const timer = setInterval(() => setFrame(f => (f + 1) % 10), 100);
    return () => clearInterval(timer);
  }, []);
  return <Text color="cyan">{'⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏'[frame]} {label}</Text>;
}

export function List({ labels, index, heading, footer, wide }: {
  labels: string[]; index: number; heading?: ReactNode; footer?: ReactNode; wide?: [string,string];
}) {
  const { columns, rows } = useWindowSize();
  const split = wide && columns >= 88 && rows >= 12;
  const count = Math.max(1, rows - (heading ? 6 : 2));
  const start = Math.max(0, Math.min(index - Math.floor(count / 2), labels.length - count));
  const row = (i: number) => <Text key={i} wrap="truncate-end" bold={i === index}
    color={i === index ? 'cyan' : undefined}>{i === index ? '› ' : '  '}{labels[i]}</Text>;
  return <Box flexDirection="column" width={Math.max(1, columns - 1)}>
    {rows >= 7 && heading}
    {split ? <Box>{wide.map((title, col) =>
      <Box key={title} width="50%" flexDirection="column">
        <Text dimColor>  {title}</Text>
        {labels.slice(col * 5, col * 5 + 5).map((_, i) => row(col * 5 + i))}
      </Box>)}</Box> : labels.slice(start, start + count).map((_, i) => row(start + i))}
    {rows >= 4 && footer}
  </Box>;
}
