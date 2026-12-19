// @vitest-environment jsdom
import { CHART_LABELS_HOOK, type Chart } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { barRadius, ChartWidget } from '@/components/widgets/chart';
import { catalogOf, english } from '@/test/catalog';

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { locale: 'en-US', catalogUrl: english, timezone: 'Asia/Ho_Chi_Minh' }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

const weekly: Chart = {
    type: 'bar',
    labels: ['2026-11-23', '2026-11-30'],
    datasets: [{ label: 'Posts', data: [3, 5] }],
    interval: 'week',
    partial: true,
};

function draw(data: Chart) {
    return render(<ChartWidget data={data} name="posts-per-week" prop="widget:posts-per-week" heading="Posts" />);
}

function fire(name: 'start' | 'finish', method: string) {
    act(() => {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    });
}

describe('ChartWidget', () => {
    it('draws its first bucket at the inline start and its values beside it, on a right-to-left page', () => {
        vi.stubGlobal('ResizeObserver', undefined);
        vi.mocked(usePage).mockReturnValue({
            props: {
                panel: {
                    locale: 'ar',
                    catalogUrl: catalogOf({ 'layout.direction': 'rtl' }),
                    formattingLocale: 'en-US',
                    timezone: 'Asia/Ho_Chi_Minh',
                },
                auth: { user: null },
            },
        } as unknown as ReturnType<typeof usePage>);
        const { container } = draw(weekly);
        const x = (element: Element | null | undefined) => Number(element?.getAttribute('x'));
        const [first, last] = [...container.querySelectorAll(`[${CHART_LABELS_HOOK}]`)];
        expect(x(first)).toBeGreaterThan(x(last));
        const value = container.querySelector('.recharts-yAxis-tick-labels .recharts-cartesian-axis-tick-value');
        expect(x(value)).toBeGreaterThan(x(first));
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

    it("shows a polar area's slice in its tooltip with the slice's value, in the chart's number format", async () => {
        vi.stubGlobal('ResizeObserver', undefined);
        const { container } = draw({
            type: 'polarArea',
            labels: ['Sponsors', 'Readers'],
            datasets: [{ label: 'Revenue', data: [1200, 3] }],
            yAxis: { currency: 'USD' },
        } as Chart);
        fireEvent.mouseEnter(container.querySelector('.recharts-sector')!);
        await act(async () => {});
        expect(container.querySelector('.recharts-tooltip-wrapper')?.textContent).toBe('Sponsors$1,200.00');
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
    });

    it('hides and shows its drawing when it is collapsible', () => {
        draw({ ...weekly, collapsible: true });
        fireEvent.click(screen.getByRole('button', { name: 'Hide Posts' }));
        expect(screen.queryAllByRole('rowheader')).toHaveLength(0);
        fireEvent.click(screen.getByRole('button', { name: 'Show Posts' }));
        expect(screen.getAllByRole('rowheader')).toHaveLength(2);
    });

    it('reloads its own prop with the filter that the user picks, once the save in flight has finished', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        draw({
            ...weekly,
            filter: {
                value: 'week',
                options: [
                    { value: 'week', label: 'Last 12 weeks' },
                    { value: 'year', label: 'This year' },
                ],
            },
        });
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
        vi.stubGlobal('ResizeObserver', undefined);
        const sections: Chart = {
            type: 'bar',
            labels: ['News', 'Guides'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        };
        const fills = (data: Chart) => {
            const { container } = render(
                <ChartWidget data={data} name="part-1" prop="" heading="Published by section" colorsGroups />,
            );
            const bars = [...container.querySelectorAll('.recharts-bar-rectangle path')];
            const shown = bars.map((bar) => bar.getAttribute('fill'));
            const style = container.querySelector<HTMLElement>('[data-chart]')!.style;
            cleanup();
            return { shown, style: (name: string) => style.getPropertyValue(name) };
        };
        const grouped = fills(sections);
        expect(grouped.shown).toEqual(['var(--color-s0)', 'var(--color-s1)']);
        expect(grouped.style('--color-s1')).not.toBe(grouped.style('--color-s0'));
        expect(fills({ ...sections, labels: ['2026-11-23', '2026-11-30'], interval: 'week' }).shown).toEqual([
            'var(--color-d0)',
            'var(--color-d0)',
        ]);
    });

    it("rounds only a stack's two ends, so the joins between its series stay square", () => {
        const sections = [
            { label: 'News', data: [1, 2] },
            { label: 'Guides', data: [2, 1] },
            { label: 'Opinion', data: [0, 1] },
        ];
        const stacked: Chart = { ...weekly, datasets: sections, stacked: true };
        expect([0, 1, 2].map((index) => barRadius(stacked, index))).toEqual([[0, 0, 4, 4], 0, [4, 4, 0, 0]]);
        expect(barRadius({ ...stacked, horizontal: true }, 0)).toEqual([4, 0, 0, 4]);
        expect(barRadius({ ...stacked, stacked: false }, 1)).toBe(4);
        expect(barRadius({ ...weekly, stacked: true }, 0)).toBe(4);
    });
});
