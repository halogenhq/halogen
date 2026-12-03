// Runs the scenarios named on the command line, or else all of them, one after another on the same seed and in a
// shuffled order, since each must pass in any order. It prints the order, so that a failing one can be replayed, and
// exits with an error when any scenario fails. Set the same variables as for a single scenario (see `support.mjs`, and
// `auth-pages.mjs` for SERVER_LOG), then run:
//
//   node examples/demo/e2e/run.mjs [posts-table list-states ...]
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const dir = fileURLToPath(new URL('.', import.meta.url));
const named = process.argv.slice(2).map((name) => name.replace(/\.mjs$/, ''));
const scenarios = named.length
    ? named
    : readdirSync(dir)
          .filter((file) => file.endsWith('.mjs') && !['run.mjs', 'support.mjs'].includes(file))
          .map((file) => file.replace(/\.mjs$/, ''))
          .map((name) => [Math.random(), name])
          .sort(([a], [b]) => a - b)
          .map(([, name]) => name);

console.log(`order: ${scenarios.join(' ')}`);
const failed = scenarios.filter((name) => {
    console.log(`\n# ${name}`);
    return spawnSync(process.execPath, [`${dir}${name}.mjs`], { stdio: 'inherit' }).status !== 0;
});
console.log(failed.length ? `\nfailed: ${failed.join(' ')}` : `\nall ${scenarios.length} passed`);
process.exitCode = failed.length ? 1 : 0;
