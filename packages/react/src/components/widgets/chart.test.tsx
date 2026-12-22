// @vitest-environment jsdom
import { CHART_LABELS_HOOK, type Chart } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ChartControls, chartMarks, ChartWidget } from '@/components/widgets/chart';
import { english } from '@/test/catalog';

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { locale: 'en-US', catalogUrl: english, timezone: 'Asia/Ho_Chi_Minh' }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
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
    return render(<ChartWidget data={data} heading={heading} />);
}

function fire(name: 'start' | 'finish', method: string) {
    act(() => {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    });
}

describe('ChartWidget', () => {
    it('draws on a canvas hidden from assistive technology, and names its legend after the chart', () => {
        draw(weekly);
        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.getByRole('img', { hidden: true }).tagName).toBe('CANVAS');
        cleanup();
        draw({ ...weekly, datasets: [...weekly.datasets, { ...weekly.datasets[0]!, label: 'Drafts' }] }, null);
        expect(screen.getByRole('list', { name: /Chart/ })).toBeTruthy();
    });

    it('marks each label of its category axis, as its axis writes it', () => {
        const { container } = draw(weekly);
        const labels = [...container.querySelectorAll(`[${CHART_LABELS_HOOK}]`)].map((label) => label.textContent);
        expect(labels).toEqual(['Nov 23', 'Nov 30']);
    });

    it('lists its values with each bucket in full, and says that the last one is still in progress', () => {
        draw(weekly);
        const rows = screen.getAllByRole('rowheader').map((header) => header.textContent);
        expect(rows).toEqual(['Nov 23, 2026', 'Nov 30, 2026 (so far)']);
    });

    it("opens its values from a line that is a whole target's height", () => {
        draw(weekly);
        expect(screen.getByText('Show the data').classList).toContain('hit-area');
    });

    it('holds its values in a region of its own height that the keyboard scrolls', () => {
        draw(weekly);
        const values = screen.getByRole('group', { name: 'Data of Posts' });
        expect(values.tabIndex).toBe(0);
        expect(values.classList).toContain('max-h-64');
    });

    it("lists a pie's slices in full in a legend named after the chart, and a single series without one", () => {
        draw({ type: 'pie', labels: ['News', 'Guides'], datasets: [{ label: 'Posts', data: [3, 5] }] }, 'Sections');
        const legend = screen.getByRole('list', { name: 'Sections legend' });
        expect(
            within(legend)
                .getAllByRole('listitem')
                .map((item) => item.textContent),
        ).toEqual(['News', 'Guides']);
        cleanup();
        draw(weekly);
        expect(screen.queryByRole('list')).toBeNull();
    });

    it('shows its empty state, with the link to where its data comes from', () => {
        draw({
            ...weekly,
            labels: [],
            datasets: [],
            emptyState: { heading: 'No posts yet', action: { label: 'Write a post', url: '/admin/posts/create' } },
        });
        expect(screen.getByText('No posts yet')).toBeTruthy();
        expect(screen.getByRole('link', { name: 'Write a post' }).getAttribute('href')).toBe('/admin/posts/create');
        expect(screen.queryByRole('img')).toBeNull();
    });

    it('holds one height whatever it draws, a lower one above a list, and its own when it is lower', () => {
        const height = (data: Chart, size?: 'compact') => {
            const { container } = render(<ChartWidget data={data} size={size} />);
            const box = container.querySelector('canvas')!.closest<HTMLElement>('[style]')!.style.blockSize;
            cleanup();
            return box;
        };
        expect((['bar', 'line', 'doughnut', 'radar'] as const).map((type) => height({ ...weekly, type }))).toEqual(
            Array(4).fill('256px'),
        );
        expect(height(weekly, 'compact')).toBe('160px');
        expect(height({ ...weekly, maxHeight: 120 })).toBe('120px');
        const labels = Array.from({ length: 20 }, (_, index) => `Section ${index}`);
        expect(height({ ...weekly, labels, horizontal: true }, 'compact')).toBe('440px');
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
        render(
            <ChartControls
                data={{ ...weekly, filter }}
                name="posts-per-week"
                prop="widget:posts-per-week"
                heading="Posts"
                open
                onOpenChange={() => {}}
            />,
        );
        fire('start', 'patch');
        fireEvent.keyDown(screen.getByRole('combobox', { name: 'Filter Posts' }), { key: 'ArrowDown' });
        fireEvent.click(await screen.findByRole('option', { name: 'This year' }));
        await act(async () => {});
        expect(reload).not.toHaveBeenCalled();

        fire('finish', 'patch');
        await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
        expect(reload.mock.calls[0][0]).toMatchObject({
            only: ['widget:posts-per-week'],
            data: { 'posts-per-week': { filter: 'year' } },
        });
    });

    it("colours each group of one series by a column, as a pie its slices, and a trend's bars alike", () => {
        const sections: Chart = {
            type: 'bar',
            labels: ['News', 'Guides'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        };
        expect(chartMarks(sections, true)).toEqual({ groups: true, marks: ['var(--chart-1)', 'var(--chart-2)'] });
        expect(chartMarks(sections, false)).toEqual({ groups: false, marks: ['var(--chart-1)'] });
        expect(chartMarks({ ...sections, interval: 'week' }, true)).toEqual({
            groups: false,
            marks: ['var(--chart-1)'],
        });
    });
});
