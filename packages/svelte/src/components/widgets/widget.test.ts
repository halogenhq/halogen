// @vitest-environment jsdom
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { draw } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { tick, type Component } from 'svelte';
import { Widgets } from '@/components/widgets/widget';

// `<Deferred>` shows its fallback for a widget whose data hasn't come, as all but the one that `page` holds.
vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    const { default: Deferred } = await import('@/test/deferred.svelte');
    return { ...(await original<typeof import('@inertiajs/svelte')>()), usePage: () => page, Deferred };
});

let mounted: (() => void)[] = [];

// What the mount changes, such as a phone's layout, shows in the next tick.
async function render(view: Component<any>, props: object) {
    const { container, unmount } = draw(() => part(view, props));
    mounted.push(unmount);
    await tick();
    return { container };
}

function cleanup() {
    for (const unmount of mounted) unmount();
    mounted = [];
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    return tick();
}

describe('Widgets', () => {
    it("stops a widget's poll while a save is in flight, and cancels the reload that the save overtakes", async () => {
        const poll = { start: vi.fn(), stop: vi.fn(), destroy: vi.fn() };
        const cancel = vi.fn();
        const spy = vi.spyOn(router, 'poll').mockReturnValue(poll as unknown as ReturnType<typeof router.poll>);
        await render(Widgets, {
            widgets: [{ name: 'posts', component: 'StatsOverviewWidget', pollingInterval: 5000 }],
        });

        const [interval, request, { mode }] = spy.mock.calls[0] as Required<Parameters<typeof router.poll>>;
        const options = (typeof request === 'function' ? request() : request) as VisitOptions;
        expect(interval).toBe(5000);
        expect(mode, 'one reload at a time').toBe('rest');
        expect(options.only).toEqual(['widget:posts']);
        expect(poll.start).toHaveBeenCalledTimes(1);
        options.onCancelToken?.({ cancel });

        await fire('start', 'patch');
        expect(poll.stop).toHaveBeenCalledTimes(1);
        expect(cancel).toHaveBeenCalled();
        options.onFinish?.({} as never);

        await fire('finish', 'patch');
        expect(poll.start).toHaveBeenCalledTimes(2);
    });
});
