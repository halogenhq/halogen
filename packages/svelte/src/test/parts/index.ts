import type { Component, Snippet } from 'svelte';
import Setup from './setup.svelte';

// What a test draws: a component or an element with what it gives it, or a text.
export type Part = { is: Component<any> | string; given: Record<string, unknown>; children?: () => Drawn };
export type Drawn = Part | string | null | Snippet | Drawn[];

export function part<C extends Component<any>>(
    is: C | string,
    given: Record<string, unknown> | null = {},
    children?: Drawn | (() => Drawn),
): Part {
    const inside = typeof children === 'function' || children === undefined ? children : () => children;
    return { is, given: given ?? {}, children: inside as Part['children'] };
}

// A component whose `setup` runs once, as its script would, and answers what it draws, which follows what it reads.
export function component<P extends object = Record<string, never>>(setup: (props: P) => () => Drawn): Component<P> {
    const drawn = (internals: unknown, props: P) =>
        (Setup as unknown as (internals: unknown, props: object) => object)(internals, { setup, props });
    return drawn as unknown as Component<P>;
}
