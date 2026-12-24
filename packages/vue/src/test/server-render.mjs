// Builds the server's bundle into a directory and renders the pages of its `pages.json` with it, as `halogen:ssr` and a
// host's Node process do: a process of its own, with no DOM and no package beside the file.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { build } from 'vite';

const [directory] = process.argv.slice(2);
await build({ configFile: 'vite.ssr.config.ts', logLevel: 'warn', build: { outDir: directory } });

const { render } = await import(pathToFileURL(join(directory, 'ssr.js')).href);
const rendered = [];
// What the renders log, which the test reads rather than the job's output.
const logged = [];
console.error = (...values) => logged.push(values.join(' '));
for (const page of JSON.parse(readFileSync(join(directory, 'pages.json'), 'utf8'))) rendered.push(await render(page));
writeFileSync(join(directory, 'rendered.json'), JSON.stringify(rendered));
writeFileSync(join(directory, 'logged.json'), JSON.stringify(logged));
