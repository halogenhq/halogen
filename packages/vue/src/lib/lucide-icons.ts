import type { IconNode } from '@halogenhq/core/registry';

// Lucide's drawings by name, each in a chunk of its own. `@lucide/vue` has no entry for them, so `lucide` is an alias
// of their folder in the Vite configs.
const icons = import.meta.glob<{ node: IconNode }>('lucide/*.mjs', { import: '__iconData' });

export async function loadLucideNode(name: string): Promise<IconNode | undefined> {
    return (await icons[Object.keys(icons).find((path) => path.endsWith(`/${name}.mjs`)) ?? '']?.())?.node;
}
