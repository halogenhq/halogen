import type { Component, Snippet } from 'svelte';
import Setup from './setup.svelte';

type Snippets = Record<string, (given?: any) => Drawn>;

// What a test draws: a component or an element with what it gives it, or a text.
export type Part = { is: Component<any> | string; given: Record<string, unknown>; snippets: Snippets };
export type Drawn = Part | string | null | undefined | Snippet | Drawn[];

// `inside` is its children, or its snippets by name.
export function part<C extends Component<any>>(
    is: C | string,
    given: object | null = {},
    inside?: Drawn | (() => Drawn) | Snippets,
): Part {
    return { is, given: (given ?? {}) as Record<string, unknown>, snippets: snippetsOf(inside) };
}

function snippetsOf(inside: Drawn | (() => Drawn) | Snippets): Snippets {
    if (inside === undefined) return {};
    if (typeof inside === 'function') return { children: inside as () => Drawn };
    const isNamed = typeof inside === 'object' && inside !== null && !Array.isArray(inside) && !('is' in inside);
    return isNamed ? (inside as Snippets) : { children: () => inside as Drawn };
}

// A component whose `setup` runs once, as its script would, and answers what it draws, which follows what it reads.
export function component<P extends object = Record<string, never>>(setup: (props: P) => () => Drawn): Component<P> {
    const drawn = (internals: unknown, props: P) =>
        (Setup as unknown as (internals: unknown, props: object) => object)(internals, { setup, props });
    return drawn as unknown as Component<P>;
}
