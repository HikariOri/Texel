import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { parse } from 'yaml';

const workflows = new URL('../../../.github/workflows/', import.meta.url);
for (const name of readdirSync(workflows).filter(file => /\.ya?ml$/.test(file)).sort()) {
  test(`${name} parses and its shell commands are YAML strings`, () => {
    const workflow = parse(readFileSync(new URL(name, workflows), 'utf8'));
    for (const [job, definition] of Object.entries<{ steps?: { run?: unknown }[] }>(workflow.jobs)) {
      for (const [index, step] of (definition.steps ?? []).entries()) {
        if ('run' in step) assert.equal(typeof step.run, 'string', `${job}.steps[${index}].run`);
      }
    }
  });
}
