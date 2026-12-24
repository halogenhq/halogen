import type { PageProps } from '@inertiajs/core';
import { cleanup } from '@testing-library/svelte';
import { tick, untrack } from 'svelte';
import { afterEach } from 'vitest';
import { page } from '@/test/page.svelte';
import { component, type Drawn } from '@/test/parts';
import { render as mount } from '@/test/render';

export { cleanup };

// A value that what a test draws follows.
export function box<T>(initial: T): { current: T } {
    let current = $state.raw(initial);
    return {
        get current() {
            return current;
        },
        set current(next) {
            current = next;
        },
    };
}

// Runs `run` as what `read` gives changes.
export function follow(read: () => unknown, run: () => void) {
    $effect(() => {
        read();
        untrack(run);
    });
}

// Mounts what `node` gives, which `rerender` replaces.
export function draw(node: () => Drawn) {
    const drawn = box(node);
    const { container, unmount } = mount(component(() => () => drawn.current()));
    const rerender = (next: () => Drawn) => {
        drawn.current = next;
        return tick();
    };
    return { container, unmount, rerender };
}

// Waits for what the mount changes too, such as a phone's layout.
export async function render(node: () => Drawn) {
    const drawn = draw(node);
    await tick();
    return drawn;
}

// Runs what changes the page, and waits until it shows.
export async function act<Result>(run: () => Result): Promise<Awaited<Result>> {
    const result = await run();
    await tick();
    return result;
}

const initial = { component: page.component, url: page.url, props: page.props };

// The page that `usePage` answers until the test ends, over the panel that the tests share.
export function showPage(url: string, { panel, ...props }: Record<string, unknown> = {}) {
    const shared = initial.props as unknown as { panel: object };
    page.url = url;
    page.props = { ...shared, ...props, panel: { ...shared.panel, ...(panel as object) } } as unknown as PageProps &
        typeof page.props;
}

afterEach(() => void Object.assign(page, initial));
