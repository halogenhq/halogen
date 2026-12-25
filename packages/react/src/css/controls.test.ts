import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const read = (path: string) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf8');

it("gives an element's `halogen-input` the utilities of the registry's input", () => {
    const [, element] = read('../../../core/css/controls.css').match(/\.halogen-input \{\s*@apply ([^;]+);/)!;
    const [, registry] = read('../components/ui/input.tsx').match(/"(h-8 [^"]+)"/)!;
    // An element's input is no file input.
    const utilities = registry.split(' ').filter((utility) => !utility.startsWith('file:'));
    expect(element.split(/\s+/)).toEqual(utilities);
});
