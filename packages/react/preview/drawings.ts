import type { IconNode } from '@halogenhq/core/registry';
import dynamicIconImports from 'lucide-react/dynamicIconImports';

type Drawn = { __iconData: { node: IconNode } };
const imports = dynamicIconImports as unknown as Record<string, () => Promise<Drawn>>;

// The drawings that a server sends for the icons that a scene names, some of them in a record's values.
export async function drawingsIn(scene: object): Promise<Record<string, IconNode>> {
    const words = new Set(JSON.stringify(scene).match(/(?<=")[a-z0-9-]+(?=")/g));
    const named = [...words].filter((word) => Object.hasOwn(imports, word));
    return Object.fromEntries(
        await Promise.all(named.map(async (name) => [name, (await imports[name]()).__iconData.node] as const)),
    );
}
