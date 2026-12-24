// @vitest-environment jsdom
import { type Chart } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { box, draw as mount } from '@/test/draw.svelte';
import { pathOf, textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { tick } from 'svelte';
import ChartWidget from '@/components/widgets/chart.svelte';
import ChartControls from '@/components/widgets/chart/chart-controls.svelte';
import ChartTools from '@/components/widgets/chart/chart-tools.svelte';
import { page } from '@/test/page.svelte';

const { panel } = page.props;
let unmount = () => {};
const cleanup = () => unmount();

beforeEach(() => {
    page.props.panel = {
        ...panel!,
        locale: 'en-US',
        formattingLocale: 'en-US',
        timezone: 'Asia/Ho_Chi_Minh',
    };
});

afterEach(() => {
    page.props.panel = panel;
    vi.restoreAllMocks();
});

const weekly: Chart = {
    type: 'bar',
    labels: ['2026-11-23', '2026-11-30'],
    datasets: [{ label: 'Posts', data: [3, 5] }],
    interval: 'week',
    partial: true,
};

function draw(data: Chart, heading: string | null = 'Posts') {
    const Drawn = component(() => {
        const withData = box(false);
        return () => [
            part(ChartTools, {
                data,
                heading,
                get withData() {
                    return withData.current;
                },
                set withData(next) {
                    withData.current = next;
                },
            }),
            part(ChartWidget, { data, heading, withData: withData.current }),
        ];
    });
    ({ unmount } = mount(() => part(Drawn)));
}

const showData = () => fireEvent.click(screen.getByRole('button', { name: 'Show the data' }));

function legend() {
    const list = within(screen.getByRole('list', { name: 'Posts legend' }));
    return list.getAllByRole('listitem').map((item) => textOf(item));
}

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    return tick();
}

describe('ChartWidget', () => {
    it('names its drawing and its legend after the chart', async () => {
        draw({ ...weekly, datasets: [...weekly.datasets, { label: 'Drafts', data: [1, 2] }] });
        expect(await screen.findByRole('application', { name: 'Posts' })).toBeTruthy();
        expect(legend()).toEqual(['Posts', 'Drafts']);
    });

    it("lists a pie's slices in its legend, and leaves one series without one", async () => {
        draw({ type: 'pie', labels: ['Zebra', 'Ant'], datasets: [{ label: 'Posts', data: [3, 5] }] });
        expect(legend()).toEqual(['Zebra', 'Ant']);
        cleanup();
        draw(weekly);
        expect(screen.queryByRole('list')).toBeNull();
    });

    it('lists its values with each bucket in full, and says that the last one is still in progress', async () => {
        draw(weekly);
        await showData();
        const rows = screen.getAllByRole('rowheader').map((header) => textOf(header));
        expect(rows).toEqual(['Nov 23, 2026', 'Nov 30, 2026 (so far)']);
    });

    it('keeps its values folded, named after the chart once they show', async () => {
        draw(weekly);
        expect(screen.queryByRole('table')).toBeNull();
        await showData();
        expect(screen.getByRole('button', { name: 'Hide the data' }).getAttribute('aria-expanded')).toBe('true');
        expect(within(screen.getByRole('group', { name: 'Data of Posts' })).getByRole('table')).toBeTruthy();
    });

    it('shows its empty state, with the link to where its data comes from', async () => {
        draw({
            ...weekly,
            labels: [],
            datasets: [],
            emptyState: {
                heading: 'No posts yet',
                action: { label: 'Write a post', url: '/admin/posts/create' },
            },
        });
        expect(screen.getByText('No posts yet')).toBeTruthy();
        expect(pathOf(screen.getByRole('link', { name: 'Write a post' }))).toBe('/admin/posts/create');
        expect(screen.queryByRole('img')).toBeNull();
    });

    it('holds the height that the chart takes', async () => {
        const { container } = mount(() => part(ChartWidget, { data: weekly, size: 'compact' }));
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });

    it('reloads its own prop with the filter that the user picks, once the save in flight has finished', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const filter = {
            value: 'week',
            options: [
                { value: 'week', label: 'Last 12 weeks' },
                { value: 'year', label: 'This year' },
            ],
        };
        mount(() =>
            part(ChartControls, {
                data: { ...weekly, filter },
                name: 'posts-per-week',
                prop: 'widget:posts-per-week',
                heading: 'Posts',
                open: true,
            }),
        );
        await fire('start', 'patch');
        await fireEvent.keyDown(screen.getByRole('combobox', { name: 'Filter Posts' }), {
            key: 'ArrowDown',
        });
        await fireEvent.click(await screen.findByRole('option', { name: 'This year' }));
        await tick();
        expect(reload).not.toHaveBeenCalled();

        await fire('finish', 'patch');
        await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
        expect(reload.mock.calls[0][0]).toMatchObject({
            only: ['widget:posts-per-week'],
            data: { 'posts-per-week': { filter: 'year' } },
        });
    });
});
