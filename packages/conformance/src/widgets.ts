import { chartColor, type Chart, type Dashboard, type Widget } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    announced,
    choose,
    click,
    find,
    focus,
    get,
    press,
    recordVisits,
    said,
    settle,
    stage,
    type Visit,
} from './harness';
import { posts, records } from './posts';
import type { Mount } from './scene';

const chart = (heading: string, more: object = {}) => ({ name: heading, component: 'ChartWidget', heading, ...more });
const weekly: Chart = {
    type: 'bar',
    labels: ['2026-11-23', '2026-11-30'],
    datasets: [{ label: 'Posts', data: [3, 5] }],
    interval: 'week',
    partial: true,
};

export type WidgetsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for what a dashboard's figures and charts say, how the user narrows, folds and hides them, and
// how they arrange the dashboard. The suite reads the reloads that the panel asks Inertia's router for, and fails as
// `runCorpus` does, on a console error or an axe violation.
export function runWidgets({ mount }: WidgetsOptions): void {
    describe('a widget', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const reloads = () => visits.map(({ options }) => ({ only: options.only, data: options.data }));
        const send = async (name: string) => {
            document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'patch' } } }));
            await settle();
        };
        // jsdom loads no other document, which the browser does for a plain link.
        const leave = async (link: HTMLElement) => {
            link.addEventListener('click', (event) => event.preventDefault());
            await click(link);
        };
        afterEach(() => localStorage.clear());

        const show = async (widget: object, data: object) => {
            await scene.clear();
            const shown = { name: 'numbers', component: 'StatsOverviewWidget', ...widget } as Widget;
            await scene.show({ widgets: [shown], data: { [shown.name]: data } });
        };

        it('that waits for its place to show asks for its data then, after the write under way', async () => {
            const watching = new Set<(entries: object[]) => void>();
            vi.stubGlobal(
                'IntersectionObserver',
                class {
                    constructor(private readonly callback: (entries: object[]) => void) {}
                    observe() {
                        watching.add(this.callback);
                    }
                    unobserve() {}
                    disconnect() {
                        watching.delete(this.callback);
                    }
                },
            );
            const widget = {
                name: 'posts',
                component: 'ChartWidget',
                heading: 'Posts',
                whenVisible: true,
                placeholderHeight: 320,
            } as Widget;
            await scene.show({ widgets: [widget], data: {} });
            const placeholder = (await get('status', 'Loading Posts')).firstElementChild as HTMLElement;
            expect(placeholder.style.blockSize).toBe('320px');
            await send('start');
            for (const show of watching) show([{ isIntersecting: true }]);
            await settle();
            expect(reloads()).toEqual([]);
            await send('finish');
            await waitFor(() => expect(reloads()).toEqual([{ only: ['widget:posts'], data: undefined }]));
        });

        describe('of figures', () => {
            const stats = (...figures: object[]) => show({}, { stats: figures });
            // What the figure `label` says.
            const figure = async (label: string) => {
                await find({ text: label });
                const terms = screen.getAllByRole('term').map(said);
                return said(screen.getAllByRole('definition')[terms.indexOf(label)]);
            };

            it('writes a figure as its format says, and a missing one as a dash', async () => {
                await stats(
                    { label: 'Fees', value: null, numeric: { currency: 'VND' } },
                    { label: 'Revenue', value: '19523.00', numeric: { currency: 'USD' } },
                    { label: 'Margin', value: '12345678901234567.25', numeric: {} },
                    { label: 'Bounce rate', value: '21%' },
                    {
                        label: 'Backups',
                        value: 1_250_000_000,
                        valueFormat: { type: 'bytes' },
                        description: 'Took :took, :count archives',
                        descriptionValues: { took: { value: 125, format: { type: 'duration' } } },
                    },
                );
                expect(await figure('Fees')).toBe('—');
                expect(await figure('Revenue')).toBe('$19,523.00');
                expect(await figure('Margin')).toBe('12,345,678,901,234,567.25');
                expect(await figure('Bounce rate')).toBe('21%');
                expect(await figure('Backups')).toBe('1.3 GB');
                await find({ text: 'Took 2 min, 5 sec, :count archives' });
                await scene.audit();
            });

            it('fills a bar toward its target', async () => {
                const sales = { label: 'Sales', value: '52.50', numeric: { currency: 'EUR' } };
                await stats({ ...sales, progress: { maxValue: '80' } });
                expect((await get('progressbar', 'Sales')).getAttribute('aria-valuetext')).toBe('€52.50 of €80.00');
                await stats({ ...sales, progress: { maxValue: 0 } });
                await find({ text: 'Sales' });
                expect(screen.queryByRole('progressbar')).toBeNull();
            });

            it('compares itself with its previous period, and links to the records it counts', async () => {
                const comparison = { change: 0.12, days: 30 };
                await stats(
                    { label: 'Published', value: 112, url: '/admin/posts?tab=published', comparison },
                    { label: 'Pending', value: 4, comparison: { change: null, days: 30 } },
                    { label: 'This month', value: 12, comparison, range: 'mtd' },
                    { label: 'This year', value: 12, comparison, range: 'ytd' },
                );
                const link = await get('link', 'Published');
                expect(link.getAttribute('href')).toMatch(/\/admin\/posts\?tab=published$/);
                await find({ text: '+12% vs the previous 30 days' });
                await find({ text: '+12% vs the same period last month' });
                await find({ text: '+12% vs the same period last year' });
                expect(screen.getAllByText(/ vs the /)).toHaveLength(3);
                expect(screen.queryByRole('link', { name: 'Pending' })).toBeNull();
            });

            it('visits a page of the panel in place, and leaves for any other address', async () => {
                await stats(
                    { label: 'Published', value: 112, url: '/admin/posts?tab=published' },
                    { label: 'Readers', value: 29, url: '/analytics' },
                );
                await click(await get('link', 'Published'));
                expect(visits.map(({ path }) => path)).toEqual(['/admin/posts']);
                await leave(await get('link', 'Readers'));
                expect(visits).toHaveLength(1);
            });

            it("draws its line in its comparison's colour, unless it names one", async () => {
                const stroke = async (more: object) => {
                    await stats({ label: 'Readers', value: 29, chart: [3, 1], ...more });
                    await find({ text: 'Readers' });
                    return document.querySelector('polyline')!.getAttribute('stroke');
                };
                const comparison = (change: number) => ({ change, days: 30 });
                expect(await stroke({ color: 'success', comparison: comparison(-0.065) })).toBe(
                    chartColor('danger', 0),
                );
                expect(await stroke({ comparison: comparison(0.1) })).toBe(chartColor('success', 0));
                expect(await stroke({ comparison: comparison(0) })).toBe(chartColor('gray', 0));
                expect(await stroke({ chartColor: 'info', comparison: comparison(-0.5) })).toBe(chartColor('info', 0));
                expect(await stroke({ color: 'warning' })).toBe(chartColor('warning', 0));
            });

            it('reloads itself alone with the range that the user picks, once the save in flight has finished', async () => {
                const ranges = ['7d', '30d', 'mtd'];
                const comparison = { change: 0.12, days: 30 };
                await stats({
                    label: 'Subscribers',
                    value: 38,
                    url: '/admin/subscribers',
                    comparison,
                    range: '30d',
                    ranges,
                });
                const name = 'Range of Subscribers';
                expect(said(await get('combobox', name))).toBe('Last 30 days');
                expect((await get('link', 'Subscribers')).contains(await get('combobox', name))).toBe(false);
                await send('start');
                await choose(name, 'Month to date');
                await settle();
                expect(reloads()).toEqual([]);
                await send('finish');
                await waitFor(() =>
                    expect(reloads()).toEqual([{ only: ['widget:numbers'], data: { numbers: { range: 'mtd' } } }]),
                );
            });

            it('shows its empty state, or nothing, without figures, and its heading over them', async () => {
                await show({}, { stats: [], emptyState: { heading: 'Nothing to count yet' } });
                await find({ text: 'Nothing to count yet' });
                await show({}, { stats: [] });
                await settle();
                expect(document.querySelector('[data-halogen-card], [data-halogen-stat]')).toBeNull();
                const fees = [
                    { label: 'Fees', value: 3 },
                    { label: 'Highest fee', value: 2 },
                ];
                await show({ heading: 'Writer fees' }, { stats: fees });
                const card = (await get('heading', 'Writer fees')).closest('[data-halogen-card]')!;
                expect(card.querySelectorAll('[data-halogen-stat]')).toHaveLength(2);
            });
        });

        describe('of a chart', () => {
            const draw = (data: object = {}, widget: object = {}) =>
                show(chart('Posts', widget), { ...weekly, ...data });

            it('names its drawing and its legend, which one series goes without', async () => {
                await draw({ datasets: [...weekly.datasets, { label: 'Drafts', data: [1, 2] }] });
                await get('application', 'Posts');
                const legend = async () =>
                    within(await get('list', 'Posts legend'))
                        .getAllByRole('listitem')
                        .map(said);
                expect(await legend()).toEqual(['Posts', 'Drafts']);
                await scene.audit();
                await draw({ type: 'pie', labels: ['Zebra', 'Ant'] });
                expect(await legend()).toEqual(['Zebra', 'Ant']);
                await draw();
                await get('application', 'Posts');
                expect(screen.queryByRole('list')).toBeNull();
            });

            it('holds the height that its drawing takes', async () => {
                await draw();
                const drawing = await get('application', 'Posts');
                expect(drawing.closest<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('220px');
            });

            it('shows its data in a table, each bucket in full and the last one as unfinished', async () => {
                await draw();
                await get('application', 'Posts');
                expect(screen.queryByRole('table')).toBeNull();
                await click(await get('button', 'Show the data'));
                const table = within(await get('group', 'Data of Posts'));
                expect(table.getAllByRole('rowheader').map(said)).toEqual(['Nov 23, 2026', 'Nov 30, 2026 (so far)']);
                expect((await get('button', 'Hide the data')).getAttribute('aria-expanded')).toBe('true');
                await scene.audit();
            });

            it('links the values in its table to the records behind them', async () => {
                const links = async (data: object) => {
                    await draw(data);
                    await click(await get('button', 'Show the data'));
                    return within(await get('group', 'Data of Posts'))
                        .getAllByRole('link')
                        .map((link) => [said(link), link.getAttribute('href')]);
                };
                const week = '/admin/posts?filter[created_at]=2026-11-23..2026-11-29';
                const points = [
                    { x: 1, y: 8 },
                    { x: 2, y: 9 },
                ];
                const tab = '/admin/posts?tab=all';
                expect(await links({ datasets: [{ label: 'Posts', data: [3, 5], urls: [week, null] }] })).toEqual([
                    ['3', week],
                ]);
                expect(
                    await links({
                        type: 'scatter',
                        labels: [],
                        interval: undefined,
                        datasets: [{ label: 'Posts', points, urls: [null, tab] }],
                    }),
                ).toEqual([['9', tab]]);
            });

            it('steps through its buckets by the keyboard, with each value once in its format', async () => {
                const datasets = [
                    { label: 'News', data: [1.37, 4.21] },
                    { label: 'Guides', data: [2.13, 3.19] },
                ];
                await draw({ type: 'line', datasets, yAxis: { currency: 'USD' } });
                const drawing = await get('application', 'Posts');
                await focus(drawing);
                await find({ text: 'Nov 23, 2026' });
                expect(screen.getByText('$1.37')).toBeTruthy();
                await press(drawing, 'ArrowRight');
                await find({ text: 'Nov 30, 2026 (so far)' });
                expect(screen.getByText('$4.21')).toBeTruthy();
            });

            it('is a picture where it has nothing to step through', async () => {
                const points = [{ x: 1, y: 2, r: 3 }];
                for (const data of [
                    { type: 'polarArea', labels: ['News'], datasets: [{ label: 'Posts', data: [3] }] },
                    { type: 'bubble', labels: [], datasets: [{ label: 'Posts', points }] },
                    { type: 'scatter', labels: [], datasets: [{ label: 'Posts', points }] },
                ]) {
                    await draw({ ...data, interval: undefined });
                    expect((await get('img', 'Posts')).getAttribute('tabindex')).toBeNull();
                }
            });

            it('hides its drawing under its title, and shows it again', async () => {
                await draw({ collapsible: true });
                await get('application', 'Posts');
                await click(await get('button', 'Hide Posts'));
                expect(screen.queryByRole('application')).toBeNull();
                await get('heading', 'Posts');
                await click(await get('button', 'Show Posts'));
                await get('application', 'Posts');
            });

            it('links to where its data comes from while it has none', async () => {
                const action = { label: 'Write a post', url: '/admin/posts/create' };
                await draw({ labels: [], datasets: [], emptyState: { heading: 'No posts yet', action } });
                await find({ text: 'No posts yet' });
                expect((await get('link', 'Write a post')).getAttribute('href')).toMatch(/\/admin\/posts\/create$/);
                expect(screen.queryByRole('application')).toBeNull();
                const guide = { label: 'Read the guide', url: 'https://example.com/guide' };
                await draw({ labels: [], datasets: [], emptyState: { heading: 'No posts yet', action: guide } });
                await leave(await get('link', 'Read the guide'));
                expect(visits).toEqual([]);
            });

            it('reloads itself alone with the filter that the user picks', async () => {
                const options = [
                    { value: 'week', label: 'Last 12 weeks' },
                    { value: 'year', label: 'This year' },
                ];
                await draw({ filter: { value: 'week', options } });
                await choose('Filter Posts', 'This year');
                await waitFor(() =>
                    expect(reloads()).toEqual([{ only: ['widget:Posts'], data: { Posts: { filter: 'year' } } }]),
                );
            });
        });

        describe('of a table', () => {
            const place = (link: HTMLElement) => link.getAttribute('href')?.replace(location.origin, '');
            const table = (more: object, on: object = {}) =>
                show(
                    { component: 'TableWidget', name: 'latest' },
                    {
                        resource: { ...posts, table: { ...posts.table, ...on } },
                        records: { data: records, current_page: 1, last_page: 1, per_page: 10, total: 3, links: [] },
                        can: { '1': ['view', 'update'], '2': ['view'], '3': [] },
                        recordActions: {},
                        query: { search: null, searchColumns: {}, sort: [], page: 1, perPage: 10, filters: {} },
                        paginated: true,
                        ...more,
                    },
                );

            it("leads its rows to their records' pages, whatever a click does on their list", async () => {
                for (const on of [{}, { recordClick: 'select' }]) {
                    await table({}, on);
                    expect(place(await get('link', 'Rust in production'))).toBe('/admin/posts/1/edit');
                    expect(place(await get('link', 'Async traits'))).toBe('/admin/posts/2');
                    expect(screen.queryByRole('link', { name: 'Zero-cost futures' })).toBeNull();
                }
                await scene.audit();
            });

            it("leads its rows where the table's record URL says", async () => {
                await table({ recordUrls: { '1': '/blog/rust-in-production', '2': null } });
                expect(place(await get('link', 'Rust in production'))).toBe('/blog/rust-in-production');
                expect(screen.queryByRole('link', { name: 'Async traits' })).toBeNull();
            });
        });

        describe('over a list', () => {
            const over = async (headings: string[], table: object = {}, more: object[] = [], loaded: object = {}) => {
                await scene.clear();
                const data = Object.fromEntries(headings.map((heading) => [`widget:${heading}`, weekly]));
                const headerWidgets = [...headings.map((heading) => chart(heading)), ...more];
                const page = { headerWidgets, ...data, ...loaded };
                await scene.show({
                    resourcePage: 'index',
                    resource: { ...posts, table: { ...posts.table, ...table } },
                    records,
                    headerActions: [],
                    props: { page },
                });
            };

            it('waits behind a button on a phone, which names it', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                await over(['Published per week', 'Readers']);
                const button = await get('button', 'Show Published per week and Readers');
                expect(button.getAttribute('aria-expanded')).toBe('false');
                expect(screen.queryByRole('application')).toBeNull();
                await click(button);
                await get('application', 'Readers');
                await click(await get('button', 'Hide Published per week and Readers'));
                expect(screen.queryByRole('application')).toBeNull();
            });

            it('names the figures that it folds without a heading, once they load', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                const figures = { name: 'sign-ups', component: 'StatsOverviewWidget' };
                await over(['Readers'], {}, [figures]);
                await get('button', 'Show the summary');
                await over(['Readers'], {}, [figures], {
                    'widget:sign-ups': { stats: [{ label: 'New subscribers', value: 3 }] },
                });
                await get('button', 'Show Readers and New subscribers');
            });

            it('stands beside the counts of its tabs once the window has room, or the user shows it', async () => {
                const tabs = ['All', 'Drafts'].map((label) => ({ name: label.toLowerCase(), label, badgeCount: true }));
                const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1600);
                await over(['Published per week'], { tabs });
                await get('button', 'Hide Published per week');
                width.mockReturnValue(1280);
                await over(['Published per week'], { tabs });
                await click(await get('button', 'Show Published per week'));
                await over(['Published per week'], { tabs });
                await get('button', 'Hide Published per week');
            });

            it('stays hidden once the user hides it, which the browser remembers', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1600);
                await over(['Published per week', 'Readers']);
                await click(await get('button', 'Hide Published per week and Readers'));
                await over(['Published per week', 'Readers']);
                const button = await get('button', 'Show Published per week and Readers');
                expect(button.getAttribute('aria-expanded')).toBe('false');
            });
        });
    });

    describe('a dashboard that keeps layouts', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const table = (name: string, more: object = {}): Widget => ({
            name,
            component: 'StatsOverviewWidget',
            heading: `The ${name}`,
            ...more,
        });
        const figures = { stats: [{ label: 'Total', value: 3 }] };
        const show = async (hidden: Widget[] = [table('fees')], layout: object = {}, more: object = {}) => {
            const dashboard = {
                title: 'Home',
                url: '/admin',
                columns: { default: 2 },
                widgets: [table('revenue'), table('orders', { pollingInterval: 5000 }), table('writers')],
                layout: { url: '/admin/layout', hidden, ...layout },
                ...more,
            } as Dashboard;
            const data = Object.fromEntries([...dashboard.widgets, ...hidden].map(({ name }) => [name, figures]));
            await scene.show({ dashboard, data });
        };
        const customize = async () => click(await get('button', 'Customize'));
        const open = async (heading: string) => click(await get('button', `Options for ${heading}`));
        const pick = async (name: string, role = 'menuitem') => {
            await click(await get(role, name));
            await waitFor(() => expect(visits).toHaveLength(1));
            return visits[0];
        };
        const shown = (visit: Visit) => (visit.data as { widgets: { name: string }[] }).widgets.map(({ name }) => name);

        it('gives each widget a handle and a menu while the user customizes it, and keeps what they show still', async () => {
            await show();
            await find({ text: 'The revenue' });
            expect(screen.queryByRole('button', { name: 'Options for The revenue' })).toBeNull();
            const button = await get('button', 'Customize');
            button.focus();
            await click(button);
            await get('button', 'Reorder The revenue');
            await get('button', 'Options for The revenue');
            expect(document.activeElement).toBe(await get('button', 'Done'));
            expect((await find({ text: 'The revenue' }))[0].closest('[inert]')).not.toBeNull();
            await scene.audit();
            await click(await get('button', 'Done'));
            expect(screen.queryByRole('button', { name: 'Options for The revenue' })).toBeNull();
        });

        it('moves a widget from the keyboard, and saves it once it drops', async () => {
            await show();
            await customize();
            const handle = await get('button', 'Reorder The revenue');
            handle.focus();
            await press(handle, ' ');
            await press(handle, 'ArrowRight');
            expect(visits).toHaveLength(0);
            await press(handle, ' ');
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['put', '/admin/layout']);
            expect(shown(visits[0])).toEqual(['orders', 'revenue', 'writers']);
        });

        it('moves, widens and removes a widget from its menu', async () => {
            await show();
            await customize();
            await open('The writers');
            expect((await get('menuitem', 'Move later')).getAttribute('aria-disabled')).toBe('true');
            await scene.audit();
            expect(shown(await pick('Move earlier'))).toEqual(['revenue', 'writers', 'orders']);

            visits.length = 0;
            await open('The orders');
            expect((await get('menuitemradio', 'Half')).getAttribute('aria-checked')).toBe('true');
            expect((await pick('Full width', 'menuitemradio')).data).toEqual({
                widgets: [{ name: 'revenue' }, { name: 'orders', columnSpan: 'full' }, { name: 'writers' }],
                hidden: ['fees'],
            });
            await waitFor(() => expect(announced()).toContain('Width of The orders: Full width'));

            visits.length = 0;
            await open('The revenue');
            const removed = await pick('Remove');
            expect(shown(removed)).toEqual(['orders', 'writers']);
            expect(removed.options.only).toEqual(['dashboard']);
            await waitFor(() => expect(announced()).toContain('Removed The revenue'));
            const beside = await get('button', 'Options for The orders');
            await waitFor(() => expect(document.activeElement).toBe(beside));
        });

        it('offers what it hides, and asks for its data alone', async () => {
            await show();
            await customize();
            await click(await get('button', 'Add'));
            const added = await pick('The fees');
            expect(shown(added)).toEqual(['revenue', 'orders', 'writers', 'fees']);
            expect(added.options.only).toEqual(['dashboard', 'widget:fees']);
        });

        it('resets once the user confirms it, and only a layout of their own', async () => {
            await show([]);
            await customize();
            expect((await get('button', 'Reset')).getAttribute('aria-disabled')).toBe('true');
            expect((await get('button', 'Add')).getAttribute('aria-disabled')).toBe('true');

            await scene.clear();
            await show([table('fees')], { customized: true });
            await customize();
            await click(await get('button', 'Reset'));
            const dialog = await get('alertdialog', 'Reset this dashboard?');
            expect(visits).toHaveLength(0);
            await click(within(dialog).getByRole('button', { name: 'Reset' }));
            await waitFor(() => expect(visits).toHaveLength(1));
            expect([visits[0].method, visits[0].path]).toEqual(['delete', '/admin/layout']);
            expect(visits[0].options.only).toEqual(['dashboard', 'widget:fees']);
            await waitFor(() => expect(announced()).toContain('Dashboard reset'));
        });

        it('says so where the user has removed every widget, and has no button without layouts', async () => {
            await show([table('fees')], { customized: true }, { widgets: [] });
            await find({ text: 'No widgets here' });
            await customize();
            await get('button', 'Add');

            await scene.clear();
            await show([], {}, { layout: undefined });
            await find({ text: 'The revenue' });
            expect(screen.queryByRole('button', { name: 'Customize' })).toBeNull();
        });
    });
}
