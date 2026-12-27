import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const read = (path: string) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf8');

const css = read('../../../core/css/controls.css');
const classesOf = (selector: string) =>
    css.split(`    ${selector} {\n        @apply `)[1]!.split(';')[0]!.split(/\s+/).sort();
const utilitiesOf = (path: string, start: string) =>
    [...read(path).matchAll(/"([^"]+)"/g)].find(([, text]) => text!.startsWith(start))![1]!.split(' ');

it("gives an element's `halogen-input` the utilities of the registry's input", () => {
    // An element's input is no file input.
    const registry = utilitiesOf('../components/ui/input.tsx', 'h-8 ').filter(
        (utility) => !utility.startsWith('file:'),
    );
    expect(classesOf('.halogen-input')).toEqual(registry.sort());
});
