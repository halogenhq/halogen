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

it("gives a group with `halogen-input` the utilities of the registry's box of chips", () => {
    const registry = utilitiesOf('../components/ui/combobox.tsx', 'flex min-h-8').map((utility) =>
        utility.replace('has-data-[slot=combobox-chip]', 'has-[.halogen-chip]'),
    );
    expect(classesOf(".halogen-input[role='group']")).toEqual([...registry, 'h-auto'].sort());
});

it("gives an element's `halogen-chip` the utilities of the registry's chip", () => {
    const registry = utilitiesOf('../components/ui/combobox.tsx', 'flex h-[calc').filter(
        (utility) => !utility.startsWith('has-data-'),
    );
    // A long name is cut short, as the panel's own chips cut it.
    expect(classesOf('.halogen-chip')).toEqual([...registry, 'has-[>button]:pe-0', 'max-w-full', 'min-w-0'].sort());
});
