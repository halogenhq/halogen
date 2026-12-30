// @vitest-environment jsdom
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, type Component, type FunctionalComponent } from 'vue';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { Widgets } from '@/components/widgets/widget';
import { render as mount } from '@/test/render';

// `<Deferred>` shows its fallback for a widget whose data hasn't come, as all but the one that `page` holds.
vi.mock('@inertiajs/vue3', async (original) => {
    const { page } = await import('@/test/page');
    const Deferred: FunctionalComponent<{ data: string }> = ({ data }, { slots }) =>
        data in page.props ? slots.default?.() : slots.fallback?.();
    Deferred.props = ['data'];
    return { ...(await original<typeof import('@inertiajs/vue3')>()), usePage: () => page, Deferred };
});

let mounted: (() => void)[] = [];

// What the mount changes, such as a phone's layout, shows in the next tick.
async function render(component: Component, props: object) {
    const { container, unmount } = mount(() => () => h(component, props));
    mounted.push(unmount);
    await nextTick();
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
    return nextTick();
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

    it('leaves a widget out of a grid narrower than the container size from which it shows', async () => {
        const { container } = await render(Widgets, {
            widgets: [{ name: 'posts', component: 'StatsOverviewWidget', visibleFrom: '3xl' }],
        });
        expect(container.querySelector('[data-slot="grid-container"].\\@container')).not.toBeNull();
        expect(container.querySelector('.\\@max-3xl\\:hidden')).not.toBeNull();
    });

    it('gives a row to a widget that it would hold alone, as the last of three on a page', async () => {
        const { container } = await render(Widgets, {
            widgets: ['first', 'second', 'third'].map((name) => ({
                name,
                component: 'StatsOverviewWidget',
            })),
        });
        const cells = [...container.querySelectorAll<HTMLElement>('[data-halogen-widget]')].map(
            (widget) => widget.parentElement!,
        );
        // From md, two to a row; the third spans its row as at the default size, so it takes no md column of its own.
        expect(cells.map((cell) => cell.style.getPropertyValue('--grid-column-md'))).toEqual([
            'span 1 / span 1',
            'span 1 / span 1',
            '',
        ]);
        expect(cells[2].style.getPropertyValue('--grid-column')).toBe('1 / -1');
    });
});

const figureOf = (label: string) =>
    screen.getByText(label).closest('[data-halogen-stat]')!.querySelector<HTMLElement>('[role="definition"]')!;

describe('StatsOverviewWidget', () => {
    it('puts the sparklines of a row all beside their figures, or all under them where one figure is long', async () => {
        const directions = async (value: string) => {
            const stats = [
                { label: 'Revenue', value, chart: [1, 3, 2] },
                { label: 'Orders', value: 92, chart: [2, 1] },
            ];
            await render(StatsOverviewWidget, { data: { stats } });
            const drawn = stats.map(({ label }) => figureOf(label).classList.contains('flex-col'));
            cleanup();
            return drawn;
        };
        expect(await directions('$19,523.00')).toEqual([false, false]);
        expect(await directions('$1,119,523.00')).toEqual([true, true]);
    });

    it('keeps the ring of a range picker inside its narrow cell', async () => {
        await render(StatsOverviewWidget, {
            name: 'audience',
            prop: 'widget:audience',
            data: { stats: [{ label: 'Orders', value: 12, range: '30d', ranges: ['30d', 'mtd'] }] },
        });
        expect((await screen.findByRole('combobox')).closest('[class~="-me-0.75"]')).toBeTruthy();
    });
});
