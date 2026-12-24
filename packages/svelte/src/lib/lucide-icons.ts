import type { IconNode } from '@halogenhq/core/registry';

// Lucide's drawings by name, each in a chunk of its own. `@lucide/svelte` lists them all in one entry, so a glob finds
// their folder, from this repository's sources and from the package in a host's `node_modules`.
const icons = import.meta.glob<{ node: IconNode }>(
    ['../../../../node_modules/@lucide/svelte/dist/icons/*.svelte', '../../../../@lucide/svelte/dist/icons/*.svelte'],
    { import: '__iconData', exhaustive: true },
);

export async function loadLucideNode(name: string): Promise<IconNode | undefined> {
    return (await icons[Object.keys(icons).find((path) => path.endsWith(`/${name}.svelte`)) ?? '']?.())?.node;
}
