// @vitest-environment jsdom
import { chartColor, type Widget } from '@halogenhq/core';
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, type Component, type FunctionalComponent } from 'vue';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import ListBand from '@/components/widgets/list-band.vue';
import { Widgets } from '@/components/widgets/widget';
import { page } from '@/test/page';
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
    localStorage.clear();
    delete page.props['widget:posts'];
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

    it('asks for a chart once it scrolls into view, after a save in flight', async () => {
        let intersect: (entries: { isIntersecting: boolean }[]) => void = () => {};
        vi.stubGlobal(
            'IntersectionObserver',
            class {
                constructor(callback: typeof intersect) {
                    intersect = callback;
                }
                observe() {}
                disconnect() {}
            },
        );
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        await render(Widgets, {
            widgets: [{ name: 'posts', component: 'ChartWidget', whenVisible: true }],
        });
        expect(screen.getByRole('status')).toBeTruthy();
        expect(reload).not.toHaveBeenCalled();

        await fire('start', 'patch');
        intersect([{ isIntersecting: true }]);
        await nextTick();
        expect(reload).not.toHaveBeenCalled();

        await fire('finish', 'patch');
        expect(reload).toHaveBeenCalledTimes(1);
        expect(reload.mock.calls[0][0]).toMatchObject({ only: ['widget:posts'] });
        vi.unstubAllGlobals();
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

    it("folds a list's band until its chart has room beside the counts, and remembers the user's choice", async () => {
        const widget: Widget = { name: 'posts', component: 'ChartWidget', heading: 'Posts per week' };
        const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1280);
        const isOpen = async () => {
            await render(ListBand, { widget });
            return !!screen.queryByRole('button', { name: 'Hide Posts per week' });
        };
        expect(await isOpen()).toBe(false);
        await fireEvent.click(screen.getByRole('button', { name: 'Show Posts per week' }));
        cleanup();
        expect(await isOpen()).toBe(true);
        cleanup();
        localStorage.clear();
        width.mockReturnValue(1600);
        expect(await isOpen()).toBe(true);
    });

    it('holds the height that a widget sets for its placeholder while its data loads', async () => {
        await render(Widgets, {
            widgets: [{ name: 'posts', component: 'ChartWidget', placeholderHeight: 320 }],
        });
        const status = screen.getByRole('status');
        expect((status.firstElementChild as HTMLElement).style.blockSize).toBe('320px');
    });
});

const figureOf = (label: string) =>
    screen.getByText(label).closest('[data-halogen-stat]')!.querySelector<HTMLElement>('[role="definition"]')!;
const shown = (label: string) => figureOf(label).textContent;

describe('StatsOverviewWidget', () => {
    it('writes a size, a length of time and the values of a description as their formats say', async () => {
        await render(StatsOverviewWidget, {
            data: {
                stats: [
                    {
                        label: 'Backups',
                        value: 1_250_000_000,
                        valueFormat: { type: 'bytes' },
                        description: 'Took :took, :count archives',
                        descriptionValues: { took: { value: 125, format: { type: 'duration' } } },
                    },
                ],
            },
        });
        const size = new Intl.NumberFormat(undefined, {
            style: 'unit',
            unit: 'gigabyte',
            maximumFractionDigits: 1,
        });
        const took = new Intl.DurationFormat(undefined, { style: 'short' }).format({
            minutes: 2,
            seconds: 5,
        });
        expect(shown('Backups')).toBe(size.format(1.25));
        expect(screen.getByText(`Took ${took}, :count archives`)).toBeTruthy();
    });

    it("draws a compared figure's line in its comparison's colour, unless the stat names one", async () => {
        const stroke = async (stat: object) => {
            await render(StatsOverviewWidget, {
                data: { stats: [{ label: 'Readers', value: 29, chart: [3, 1], ...stat }] },
            });
            const line = document.querySelector('polyline')?.getAttribute('stroke');
            cleanup();
            return line;
        };
        expect(await stroke({ color: 'success', comparison: { change: -0.065, days: 30 } })).toBe(
            chartColor('danger', 0),
        );
        expect(await stroke({ comparison: { change: 0.1, days: 30 } })).toBe(chartColor('success', 0));
        expect(await stroke({ comparison: { change: 0, days: 30 } })).toBe(chartColor('gray', 0));
        expect(await stroke({ chartColor: 'info', comparison: { change: -0.5, days: 30 } })).toBe(
            chartColor('info', 0),
        );
        expect(await stroke({ color: 'warning' })).toBe(chartColor('warning', 0));
    });

    it('lays out every tile alike, with a sparkline at the end of the value row rather than under the tile', async () => {
        await render(StatsOverviewWidget, {
            data: {
                stats: [
                    {
                        label: 'New subscribers',
                        value: 38,
                        chart: [1, 3, 2],
                        comparison: { change: 0.1, days: 30 },
                    },
                    { label: 'Upcoming meetups', value: 3 },
                ],
            },
        });
        expect(figureOf('New subscribers').getAttribute('role')).toBe('definition');
        expect(figureOf('New subscribers').firstElementChild?.textContent).toBe('38');
        expect(figureOf('New subscribers').querySelector('svg')).not.toBeNull();
        expect(figureOf('Upcoming meetups').getAttribute('role')).toBe('definition');
        expect(figureOf('Upcoming meetups').firstElementChild?.textContent).toBe('3');
        expect(figureOf('Upcoming meetups').querySelector('svg')).toBeNull();
    });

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

    it("compares the month or the year so far with the same stretch of the one before, and a screen's figure offers no picker", async () => {
        const ranged = (range: string, label: string) => ({
            label,
            value: 12,
            comparison: { change: 0.5, days: 21 },
            range,
            ranges: ['30d', 'mtd', 'ytd'] as [string, ...string[]],
        });
        await render(StatsOverviewWidget, {
            data: { stats: [ranged('mtd', 'This month'), ranged('ytd', 'This year')] },
        });
        expect(screen.getByText('+50% vs the same period last month')).toBeTruthy();
        expect(screen.getByText('+50% vs the same period last year')).toBeTruthy();
        expect(screen.queryByRole('combobox')).toBeNull();
    });

    it('keeps the ring of a range picker inside its narrow cell', async () => {
        await render(StatsOverviewWidget, {
            name: 'audience',
            prop: 'widget:audience',
            data: { stats: [{ label: 'Orders', value: 12, range: '30d', ranges: ['30d', 'mtd'] }] },
        });
        expect((await screen.findByRole('combobox')).closest('[class~="-me-0.75"]')).toBeTruthy();
    });

    it('shares one card among its figures, with its heading over them', async () => {
        const stats = [
            { label: 'Fees', value: 3 },
            { label: 'Highest fee', value: 2 },
        ];
        const { container } = await render(StatsOverviewWidget, {
            data: { stats },
            heading: 'Writer fees this month',
        });
        const [card, ...others] = container.querySelectorAll<HTMLElement>('[data-halogen-card]');
        expect(others).toEqual([]);
        expect(within(card).getByRole('heading', { name: 'Writer fees this month' })).toBeTruthy();
        expect(card.querySelectorAll('[data-halogen-stat]')).toHaveLength(2);
    });

    it('draws nothing without figures and an empty state, so that its page keeps no gap for it', async () => {
        const { container } = await render(StatsOverviewWidget, { data: { stats: [] } });
        expect(container.childElementCount).toBe(0);
    });
});
