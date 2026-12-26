import type { PageProps } from '@inertiajs/core';
import { afterEach } from 'vitest';
import { nextTick, shallowRef, type VNodeChild } from 'vue';
import { page } from '@/test/page';
import { render as mount } from '@/test/render';

let mounted: (() => void)[] = [];

// Mounts what `node` gives, which `rerender` replaces.
export function draw(node: () => VNodeChild, target?: HTMLElement) {
    const drawn = shallowRef(node);
    const { container, unmount } = mount(() => () => drawn.value(), target);
    mounted.push(unmount);
    const rerender = (next: () => VNodeChild) => {
        drawn.value = next;
        return nextTick();
    };
    return { container, unmount, rerender };
}

// Waits for what the mount changes too, such as a phone's layout.
export async function render(node: () => VNodeChild, target?: HTMLElement) {
    const drawn = draw(node, target);
    await nextTick();
    return drawn;
}

// Runs what changes the page, and waits until it shows.
export async function act<Result>(run: () => Result): Promise<Awaited<Result>> {
    const result = await run();
    await nextTick();
    return result;
}

// Takes away what the test has mounted so far, which the end of the test does by itself.
export function cleanup() {
    for (const unmount of mounted) unmount();
    mounted = [];
}

const initial = { component: page.component, url: page.url, props: page.props };

// The page that `usePage` answers until the test ends, over the panel that the tests share.
export function showPage(url: string, { panel, ...props }: Record<string, unknown> = {}) {
    const shared = initial.props as unknown as { panel: object };
    page.url = url;
    page.props = {
        ...shared,
        ...props,
        panel: { ...shared.panel, ...(panel as object) },
    } as unknown as PageProps & typeof page.props;
}

afterEach(() => void Object.assign(page, initial));
