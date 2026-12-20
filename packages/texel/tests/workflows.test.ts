import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { parse } from 'yaml';

const workflows = new URL('../../../.github/workflows/', import.meta.url);

test('release only publishes on tag pushes after CI and all platform builds', () => {
  const ci = parse(readFileSync(new URL('ci.yml', workflows),'utf8'));
  const release = parse(readFileSync(new URL('release.yml', workflows),'utf8'));
  assert.ok(Object.hasOwn(ci.on, 'workflow_call'));
  assert.equal(release.jobs.ci.uses,'./.github/workflows/ci.yml');
  const engines = release.jobs['build-engine'].strategy.matrix.include as {target:string}[];
  const cli = JSON.parse(readFileSync(new URL('../../../packages/texel/package.json', import.meta.url),'utf8'));
  assert.deepEqual(engines.map(e=>'@texel/engine-'+e.target).sort(),Object.keys(cli.optionalDependencies).sort());
  const {needs,steps} = release.jobs.publish;
  assert.deepEqual(needs, ['ci','build-engine','pack-js']);
  const npm = steps.findIndex((s:{run?:string}) => s.run === 'node scripts/release-npm.mjs artifacts --publish');
  const github = steps.findIndex((s:{uses?:string}) => s.uses?.startsWith('softprops/action-gh-release@'));
  assert.ok(npm > 0 && github > npm);
  for (const i of [npm,github]) {
    assert.equal(steps[i].if, "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')");
  }
});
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
