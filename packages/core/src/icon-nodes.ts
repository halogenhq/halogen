import type { SharedProps } from './contract.gen';
import { isObject } from './json';
import type { IconNode } from './registry';

// The drawings that the responses carried, by icon: a lucide icon's name or an icon set's `custom:` one. An icon has one
// drawing in a release, so each stays for the pages after its own.
const drawings = new Map<string, IconNode>();

export function iconNode(name: string): IconNode | undefined {
    return drawings.get(name);
}

// The drawings that `value` holds beside its names, its resource's among them: a JSON answer, a flash or a notification.
export function keepIconNodes(value: unknown): void {
    if (!isObject(value)) return;
    for (const nodes of [value.iconNodes, value.recordIconNodes]) {
        if (!isObject(nodes)) continue;
        for (const [name, node] of Object.entries(nodes)) drawings.set(name, node as IconNode);
    }
    keepIconNodes(value.resource);
}

// Those of a page's own props and of each prop that loads by itself. A renderer calls it before it renders the page.
export function keepPageIconNodes(props: Record<string, unknown>): void {
    keepIconNodes(props);
    Object.values(props).forEach(keepIconNodes);
    const { panel } = props as Partial<SharedProps>;
    panel?.navigation?.forEach(keepIconNodes);
    keepIconNodes(panel?.userMenu);
    keepIconNodes(panel?.tenant?.menu);
}
