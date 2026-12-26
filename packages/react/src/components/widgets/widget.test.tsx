// @vitest-environment jsdom
import { chartColor, type Widget } from '@halogenhq/core';
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { ListBand } from '@/components/widgets/list-band';
import { Widgets } from '@/components/widgets/widget';
import { english } from '@/test/catalog';

const data = vi.hoisted(() => ({}) as Record<string, unknown>);

// `<Deferred>` shows its fallback for a widget whose data hasn't come, as all but the one that `data` holds.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en', catalogUrl: english }, ...data }, rescuedProps: [] }),
    Deferred: (props: { data: string; fallback: ReactNode; children: ReactNode }) =>
        props.data in data ? props.children : props.fallback,
}));

afterEach(() => {
    cleanup();
    localStorage.clear();
    for (const prop of Object.keys(data)) delete data[prop];
    vi.restoreAllMocks();
});

function fire(name: 'start' | 'finish', method: string) {
    act(() => {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    });
}

describe('Widgets', () => {
    it("stops a widget's poll while a save is in flight, and cancels the reload that the save overtakes", () => {
        const poll = { start: vi.fn(), stop: vi.fn(), destroy: vi.fn() };
        const cancel = vi.fn();
        const spy = vi.spyOn(router, 'poll').mockReturnValue(poll as unknown as ReturnType<typeof router.poll>);
        render(<Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', pollingInterval: 5000 }]} />);

        const [interval, request, { mode }] = spy.mock.calls[0] as Required<Parameters<typeof router.poll>>;
        const options = (typeof request === 'function' ? request() : request) as VisitOptions;
        expect(interval).toBe(5000);
        expect(mode, 'one reload at a time').toBe('rest');
        expect(options.only).toEqual(['widget:posts']);
        expect(poll.start).toHaveBeenCalledTimes(1);
        options.onCancelToken?.({ cancel });

        fire('start', 'patch');
        expect(poll.stop).toHaveBeenCalledTimes(1);
        expect(cancel).toHaveBeenCalled();
        options.onFinish?.({} as never);

        fire('finish', 'patch');
        expect(poll.start).toHaveBeenCalledTimes(2);
    });

    it('asks for a chart once it scrolls into view, after a save in flight', () => {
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
        render(<Widgets widgets={[{ name: 'posts', component: 'ChartWidget', whenVisible: true }]} />);
        expect(screen.getByRole('status')).toBeTruthy();
        expect(reload).not.toHaveBeenCalled();

        fire('start', 'patch');
        act(() => intersect([{ isIntersecting: true }]));
        expect(reload).not.toHaveBeenCalled();

        fire('finish', 'patch');
        expect(reload).toHaveBeenCalledTimes(1);
        expect(reload.mock.calls[0][0]).toMatchObject({ only: ['widget:posts'] });
        vi.unstubAllGlobals();
    });

    it('leaves a widget out of a grid narrower than the container size from which it shows', () => {
        const { container } = render(
            <Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', visibleFrom: '3xl' }]} />,
        );
        expect(container.querySelector('[data-slot="grid-container"].\\@container')).not.toBeNull();
        expect(container.querySelector('.\\@max-3xl\\:hidden')).not.toBeNull();
    });

    it('gives a row to a widget that it would hold alone, as the last of three on a page', () => {
        const { container } = render(
            <Widgets
                widgets={['first', 'second', 'third'].map((name) => ({ name, component: 'StatsOverviewWidget' }))}
            />,
        );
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

    it("keeps a list's header widgets behind a button on a phone, named by their headings, which hides them again", () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        const charts = ['Published per week', 'Readers'].map((heading) => ({
            name: heading,
            component: 'ChartWidget',
            heading,
        }));
        const { container } = render(<Widgets widgets={charts} aboveList />);
        expect(container.querySelector('[data-halogen-widget]')).toBeNull();
        const show = screen.getByRole('button', { name: 'Show Published per week and Readers' });
        expect(show.getAttribute('aria-expanded')).toBe('false');
        fireEvent.click(show);
        expect(container.querySelectorAll('[data-halogen-widget]')).toHaveLength(2);
        const hide = screen.getByRole('button', { name: 'Hide Published per week and Readers' });
        expect(hide.getAttribute('aria-expanded')).toBe('true');
        expect(document.getElementById(hide.getAttribute('aria-controls')!)).not.toBeNull();
        fireEvent.click(hide);
        expect(container.querySelector('[data-halogen-widget]')).toBeNull();
    });

    it("shows a list's header widgets on a wide screen until the user hides them, which the browser remembers", () => {
        const list = <Widgets widgets={[{ name: 'week', component: 'ChartWidget', heading: 'This week' }]} aboveList />;
        const { container } = render(list);
        expect(container.querySelector('[data-halogen-widget]')).not.toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Hide This week' }));
        cleanup();
        render(list);
        expect(screen.getByRole('button', { name: 'Show This week' }).getAttribute('aria-expanded')).toBe('false');
    });

    it("folds a list's band until its chart has room beside the counts, and remembers the user's choice", () => {
        const widget: Widget = { name: 'posts', component: 'ChartWidget', heading: 'Posts per week' };
        const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1280);
        const isOpen = () => {
            render(
                <ListBand
                    widget={widget}
                    counts={{ ref: () => {}, subscribe: () => () => {}, getSnapshot: () => null }}
                />,
            );
            return !!screen.queryByRole('button', { name: 'Hide Posts per week' });
        };
        expect(isOpen()).toBe(false);
        fireEvent.click(screen.getByRole('button', { name: 'Show Posts per week' }));
        cleanup();
        expect(isOpen()).toBe(true);
        cleanup();
        localStorage.clear();
        width.mockReturnValue(1600);
        expect(isOpen()).toBe(true);
    });

    it("puts a chart's toggle in its card's header, which leaves the title when it hides the drawing", async () => {
        const chart = { type: 'bar', labels: ['News'], datasets: [{ label: 'Posts', data: [3] }], collapsible: true };
        data['widget:posts'] = chart;
        render(<Widgets widgets={[{ name: 'posts', component: 'ChartWidget', heading: 'Posts' }]} />);
        const hide = await screen.findByRole('button', { name: 'Hide Posts' });
        expect(hide.closest('[data-halogen-card]')?.querySelector('h2')?.textContent).toBe('Posts');
        expect(await screen.findByRole('application', { name: 'Posts' })).toBeTruthy();
        fireEvent.click(hide);
        expect(screen.queryByRole('application')).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Show Posts' }));
        expect(await screen.findByRole('application', { name: 'Posts' })).toBeTruthy();
    });

    it('holds the height that a widget sets for its placeholder while its data loads', () => {
        render(<Widgets widgets={[{ name: 'posts', component: 'ChartWidget', placeholderHeight: 320 }]} />);
        const status = screen.getByRole('status');
        expect((status.firstElementChild as HTMLElement).style.blockSize).toBe('320px');
    });
});

const figureOf = (label: string) =>
    screen.getByText(label).closest('[data-halogen-stat]')!.querySelector<HTMLElement>('[role="definition"]')!;
const shown = (label: string) => figureOf(label).textContent;

describe('StatsOverviewWidget', () => {
    it('shows an amount of money in its currency, and a missing figure as a dash', () => {
        render(
            <StatsOverviewWidget
                data={{
                    stats: [
                        { label: 'Fees', value: 0, numeric: { currency: 'VND' } },
                        { label: 'Highest fee', value: null, numeric: { currency: 'VND' } },
                    ],
                }}
            />,
        );
        expect(shown('Fees')).toBe(new Intl.NumberFormat(undefined, { style: 'currency', currency: 'VND' }).format(0));
        expect(shown('Highest fee')).toBe('—');
    });

    it('formats the text of an exact decimal under its number format, and shows other text as it is', () => {
        render(
            <StatsOverviewWidget
                data={{
                    stats: [
                        { label: 'Revenue', value: '19523.00', numeric: { currency: 'USD' } },
                        { label: 'Margin', value: '12345678901234567.25', numeric: {} },
                        { label: 'Bounce rate', value: '21%' },
                        { label: 'Year', value: '2026' },
                    ],
                }}
            />,
        );
        expect(shown('Revenue')).toBe('$19,523.00');
        expect(shown('Margin')).toBe('12,345,678,901,234,567.25');
        expect(shown('Bounce rate')).toBe('21%');
        expect(shown('Year')).toBe('2026');
    });

    it('writes a size, a length of time and the values of a description as their formats say', () => {
        render(
            <StatsOverviewWidget
                data={{
                    stats: [
                        {
                            label: 'Backups',
                            value: 1_250_000_000,
                            valueFormat: { type: 'bytes' },
                            description: 'Took :took, :count archives',
                            descriptionValues: { took: { value: 125, format: { type: 'duration' } } },
                        },
                    ],
                }}
            />,
        );
        const size = new Intl.NumberFormat(undefined, { style: 'unit', unit: 'gigabyte', maximumFractionDigits: 1 });
        const took = new Intl.DurationFormat(undefined, { style: 'short' }).format({ minutes: 2, seconds: 5 });
        expect(shown('Backups')).toBe(size.format(1.25));
        expect(screen.getByText(`Took ${took}, :count archives`)).toBeTruthy();
    });

    it('fills a bar toward its target, which it writes as the value', () => {
        const stat = {
            label: 'Sales',
            value: '52.50',
            numeric: { currency: 'EUR' },
            progress: { maxValue: '80', thresholds: [{ from: 50, color: 'warning' as const }] },
        };
        render(<StatsOverviewWidget data={{ stats: [stat] }} />);
        const bar = screen.getByRole('progressbar', { name: 'Sales' });
        expect(bar.getAttribute('aria-valuetext')).toBe('€52.50 of €80.00');
        expect(screen.getByText('of €80.00')).toBeTruthy();
        cleanup();
        render(<StatsOverviewWidget data={{ stats: [{ ...stat, progress: { maxValue: 0 } }] }} />);
        expect(screen.queryByRole('progressbar')).toBeNull();
        expect(screen.queryByText(/^of /)).toBeNull();
    });

    it('compares a figure with its previous period, and links to the records it counts', () => {
        render(
            <StatsOverviewWidget
                data={{
                    stats: [
                        {
                            label: 'Published',
                            value: 112,
                            icon: 'newspaper',
                            url: '/admin/posts?tab=published',
                            comparison: { change: 0.12, days: 30 },
                        },
                        { label: 'Pending comments', value: 4, comparison: { change: null, days: 30 } },
                    ],
                }}
            />,
        );
        const published = screen.getByRole('link', { name: 'Published' });
        expect(published.getAttribute('href')).toBe('/admin/posts?tab=published');
        const tile = published.closest('[data-halogen-stat]')!;
        expect(tile.querySelector('[role="term"] svg')).toBeTruthy();
        expect(within(tile as HTMLElement).getByText('+12% vs the previous 30 days')).toBeTruthy();
        expect(screen.getByText('Pending comments').closest('a')).toBeNull();
        expect(screen.getAllByText(/vs the previous/)).toHaveLength(1);
    });

    it("draws a compared figure's line in its comparison's colour, unless the stat names one", () => {
        const stroke = (stat: object) => {
            render(<StatsOverviewWidget data={{ stats: [{ label: 'Readers', value: 29, chart: [3, 1], ...stat }] }} />);
            const line = document.querySelector('polyline')?.getAttribute('stroke');
            cleanup();
            return line;
        };
        expect(stroke({ color: 'success', comparison: { change: -0.065, days: 30 } })).toBe(chartColor('danger', 0));
        expect(stroke({ comparison: { change: 0.1, days: 30 } })).toBe(chartColor('success', 0));
        expect(stroke({ comparison: { change: 0, days: 30 } })).toBe(chartColor('gray', 0));
        expect(stroke({ chartColor: 'info', comparison: { change: -0.5, days: 30 } })).toBe(chartColor('info', 0));
        expect(stroke({ color: 'warning' })).toBe(chartColor('warning', 0));
    });

    it('lays out every tile alike, with a sparkline at the end of the value row rather than under the tile', () => {
        render(
            <StatsOverviewWidget
                data={{
                    stats: [
                        {
                            label: 'New subscribers',
                            value: 38,
                            chart: [1, 3, 2],
                            comparison: { change: 0.1, days: 30 },
                        },
                        { label: 'Upcoming meetups', value: 3 },
                    ],
                }}
            />,
        );
        expect(figureOf('New subscribers').getAttribute('role')).toBe('definition');
        expect(figureOf('New subscribers').firstElementChild?.textContent).toBe('38');
        expect(figureOf('New subscribers').querySelector('svg')).not.toBeNull();
        expect(figureOf('Upcoming meetups').getAttribute('role')).toBe('definition');
        expect(figureOf('Upcoming meetups').firstElementChild?.textContent).toBe('3');
        expect(figureOf('Upcoming meetups').querySelector('svg')).toBeNull();
    });

    it('puts the sparklines of a row all beside their figures, or all under them where one figure is long', () => {
        const directions = (value: string) => {
            const stats = [
                { label: 'Revenue', value, chart: [1, 3, 2] },
                { label: 'Orders', value: 92, chart: [2, 1] },
            ];
            render(<StatsOverviewWidget data={{ stats }} />);
            const drawn = stats.map(({ label }) => figureOf(label).classList.contains('flex-col'));
            cleanup();
            return drawn;
        };
        expect(directions('$19,523.00')).toEqual([false, false]);
        expect(directions('$1,119,523.00')).toEqual([true, true]);
    });

    it('reloads its own prop with the range that the user picks, once the save in flight has finished', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const stat = {
            label: 'New subscribers',
            value: 38,
            comparison: { change: 0.12, days: 30 },
            range: '30d',
            ranges: ['7d', '30d', '90d', 'mtd'] as [string, ...string[]],
        };
        render(
            <StatsOverviewWidget data={{ stats: [stat] }} name="audience-overview" prop="widget:audience-overview" />,
        );
        const picker = await screen.findByRole('combobox', { name: 'Range of New subscribers' });
        expect(picker.textContent).toBe('Last 30 days');
        expect(screen.getByText('+12% vs the previous 30 days')).toBeTruthy();
        fire('start', 'patch');
        fireEvent.keyDown(picker, { key: 'ArrowDown' });
        expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
            'Last 7 days',
            'Last 30 days',
            'Last 90 days',
            'Month to date',
        ]);
        fireEvent.click(screen.getByRole('option', { name: 'Month to date' }));
        await act(async () => {});
        expect(reload).not.toHaveBeenCalled();

        fire('finish', 'patch');
        await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
        expect(reload.mock.calls[0][0]).toMatchObject({
            only: ['widget:audience-overview'],
            data: { 'audience-overview': { range: 'mtd' } },
        });
    });

    it("compares the month or the year so far with the same stretch of the one before, and a screen's figure offers no picker", () => {
        const ranged = (range: string, label: string) => ({
            label,
            value: 12,
            comparison: { change: 0.5, days: 21 },
            range,
            ranges: ['30d', 'mtd', 'ytd'] as [string, ...string[]],
        });
        render(<StatsOverviewWidget data={{ stats: [ranged('mtd', 'This month'), ranged('ytd', 'This year')] }} />);
        expect(screen.getByText('+50% vs the same period last month')).toBeTruthy();
        expect(screen.getByText('+50% vs the same period last year')).toBeTruthy();
        expect(screen.queryByRole('combobox')).toBeNull();
    });

    it('stretches the link of a figure that picks a range over its tile, with the picker outside the link', async () => {
        const stat = {
            label: 'New subscribers',
            value: 38,
            url: '/admin/forge/subscribers',
            comparison: { change: null, days: 7 },
            range: '7d',
            ranges: ['7d', '30d'] as [string, ...string[]],
        };
        render(
            <StatsOverviewWidget data={{ stats: [stat] }} name="audience-overview" prop="widget:audience-overview" />,
        );
        const link = screen.getByRole('link', { name: 'New subscribers' });
        expect(link.getAttribute('href')).toBe('/admin/forge/subscribers');
        const picker = await screen.findByRole('combobox', { name: 'Range of New subscribers' });
        expect(link.contains(picker)).toBe(false);
    });

    it('shows its empty state when it has no figures, with no heading of its own', () => {
        render(<StatsOverviewWidget data={{ stats: [], emptyState: { heading: 'Nothing to count yet' } }} />);
        const title = screen.getByText('Nothing to count yet');
        expect(title.tagName).toBe('P');
        const state = title.closest('[data-halogen-empty-state]') as HTMLElement;
        expect(state.querySelector('svg')).not.toBeNull();
    });

    it('shares one card among its figures, with its heading over them', () => {
        const stats = [
            { label: 'Fees', value: 3 },
            { label: 'Highest fee', value: 2 },
        ];
        const { container } = render(<StatsOverviewWidget data={{ stats }} heading="Writer fees this month" />);
        const [card, ...others] = container.querySelectorAll<HTMLElement>('[data-halogen-card]');
        expect(others).toEqual([]);
        expect(within(card).getByRole('heading', { name: 'Writer fees this month' })).toBeTruthy();
        expect(card.querySelectorAll('[data-halogen-stat]')).toHaveLength(2);
    });

    it('draws nothing without figures and an empty state, so that its page keeps no gap for it', () => {
        const { container } = render(<StatsOverviewWidget data={{ stats: [] }} />);
        expect(container.childElementCount).toBe(0);
    });
});
