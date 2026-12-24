import type { IconNode } from '@halogenhq/core/registry';

// Lucide's drawings by name, each in a chunk of its own. `@lucide/svelte` lists them all in one entry, so `lucide`
// is an alias of their folder in the Vite configs.
const icons = import.meta.glob<{ node: IconNode }>('lucide/*.svelte', { import: '__iconData' });

export async function loadLucideNode(name: string): Promise<IconNode | undefined> {
    return (await icons[Object.keys(icons).find((path) => path.endsWith(`/${name}.svelte`)) ?? '']?.())?.node;
}
