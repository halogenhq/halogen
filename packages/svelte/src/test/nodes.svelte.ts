import { cleanup as unmount } from '@testing-library/svelte';
import { tick, type Component, type ComponentProps } from 'svelte';
import { afterEach } from 'vitest';
import { page } from '@/test/page.svelte';
import Owner from './owner.svelte';
import { render as mount } from './render';
import Root from './root.svelte';

type Children = string | Node[] | (() => Node);
export type Node =
    | string
    | null
    | undefined
    | false
    | Node[]
    | { of: string | Component<any>; props: object; parts: Record<string, ((given?: any) => Node) | undefined> };

// An element or a component of a test's tree, with its props and its children or its snippets by name.
export function node<C extends string | Component<any, any, any>>(
    of: C,
    props?: (C extends Component<any, any, any> ? Partial<ComponentProps<C>> : Record<string, unknown>) | null,
    children?: Children | Record<string, (given?: any) => Node>,
): Node {
    const parts =
        children === undefined || (typeof children === 'object' && !Array.isArray(children))
            ? (children as Record<string, () => Node> | undefined)
            : { children: typeof children === 'function' ? children : () => children };
    return { of: of as string | Component<any>, props: props ?? {}, parts: parts ?? {} };
}

// A component that a test writes, whose `setup` runs once and returns what draws it.
export function component<Props extends object = object>(setup: (props: Props) => () => Node): Component<Props> {
    return ((internals: any, props: Props) =>
        (Owner as Component<any>)(internals, { setup, props })) as unknown as Component<Props>;
}

// A value that a test's own component holds in state.
export function box<Value>(initial: Value): { value: Value } {
    let value = $state.raw(initial);
    return {
        get value() {
            return value;
        },
        set value(next) {
            value = next;
        },
    };
}

// Draws what `given` gives, which `rerender` replaces.
export function draw(given: () => Node) {
    const { container, unmount, rerender } = mount(Root, { draw: given });
    return { container, unmount, rerender: (next: () => Node) => rerender({ draw: next }) };
}

// As `draw`, once what the mount changes shows too, such as a phone's layout.
export async function render(given: () => Node) {
    const drawn = draw(given);
    await tick();
    return drawn;
}

// Runs what changes the page, and waits until it shows.
export async function act<Result>(run: () => Result): Promise<Awaited<Result>> {
    const result = await run();
    await tick();
    return result;
}

export const cleanup = () => unmount();

const initial = { component: page.component, url: page.url, props: page.props };

// The page that `usePage` answers until the test ends, over the panel that the tests share.
export function showPage(url: string, { panel, ...props }: Record<string, unknown> = {}) {
    const shared = initial.props as unknown as { panel: object };
    page.url = url;
    page.props = {
        ...shared,
        ...props,
        panel: { ...shared.panel, ...(panel as object) },
    } as unknown as typeof page.props;
}

afterEach(() => void Object.assign(page, initial));
