import type { SharedProps } from './contract.gen';
import { isObject } from './json';
import type { IconNode } from './registry';
import { reportFailure } from './report-failure';

// The drawings that the responses carried, by icon: a lucide icon's name or an icon set's `custom:` one. An icon has one
// drawing in a release, so each stays for the pages after its own.
const drawings = new Map<string, IconNode>();

export function iconNode(name: string): IconNode | undefined {
    return drawings.get(name);
}

const undrawn = new Set<string>();

// Reports a name that has no drawing, once: the server draws the names that it sends, and a `custom:` one needs a set or
// a module that draws it.
/** @internal */
export function reportUndrawnIcon(name: string): void {
    if (undrawn.has(name)) return;
    undrawn.add(name);
    reportFailure(
        new Error(
            name.startsWith('custom:')
                ? `halogen: no icon set draws "${name}" and no asset module registers it.`
                : `halogen: the server sent no drawing of the icon "${name}". Import it from your framework's Lucide package.`,
        ),
    );
}

// The name of an icon in words, without its `custom:`: "Graduation cap" of `graduation-cap`.
/** @internal */
export function iconLabel(name: string): string {
    const words = name.replace(/^custom:/, '').replaceAll('-', ' ');
    return words.charAt(0).toUpperCase() + words.slice(1);
}

// The drawings that `value` holds beside its names, its resource's and its entries' among them, and those of the icons
// that the icon pickers of its form and its filters hold: a JSON answer, a flash or a notification.
/** @internal */
export function keepIconNodes(value: unknown): void {
    if (!isObject(value)) return;
    keep(value.iconNodes);
    keep(value.recordIconNodes);
    for (const label of childrenOf(value.optionLabels)) if (!Array.isArray(label)) keep(label);
    for (const nested of [value.lazyEntries, value.filterForms]) childrenOf(nested).forEach(keepIconNodes);
    for (const nested of [value.resource, value.states, value.content]) keepIconNodes(nested);
}

const childrenOf = (value: unknown): unknown[] => (isObject(value) ? Object.values(value) : []);

function keep(nodes: unknown): void {
    if (!isObject(nodes)) return;
    for (const [name, node] of Object.entries(nodes)) drawings.set(name, node as IconNode);
}

// Those of a page's own props and of each prop that loads by itself, but for `record`, whose names are the model's
// columns. A renderer calls it before it renders the page.
/** @internal */
export function keepPageIconNodes(props: Record<string, unknown>): void {
    keepIconNodes(props);
    for (const [name, prop] of Object.entries(props)) if (name !== 'record') keepIconNodes(prop);
    const { panel } = props as Partial<SharedProps>;
    panel?.navigation?.forEach(keepIconNodes);
    keepIconNodes(panel?.userMenu);
    keepIconNodes(panel?.tenant?.menu);
}
