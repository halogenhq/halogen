// @vitest-environment jsdom
import { type Chart } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ChartWidget } from '@/components/widgets/chart';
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

const linked: Chart = {
    ...weekly,
    datasets: [
        { label: 'Posts', data: [3, 5], urls: ['/admin/posts?filter[created_at]=2026-11-23..2026-11-29', null] },
    ],
};
const plotted: Chart = {
    type: 'scatter',
    labels: [],
    datasets: [
        {
            label: 'Posts',
            points: [
                { x: 1, y: 8 },
                { x: 2, y: 9 },
            ],
            urls: [null, '/admin/posts?tab=all'],
        },
    ],
};
const links = (container: ParentNode) =>
    [...container.querySelectorAll('td a')].map((link) => [link.textContent!.trim(), link.getAttribute('href')]);

describe('ChartWidget', () => {
    it('holds the height that the chart takes', () => {
        const { container } = render(<ChartWidget data={weekly} size="compact" />);
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });

    it('links the values in its table to the records behind them', () => {
        expect(links(render(<ChartWidget data={linked} withData />).container)).toEqual([
            ['3', '/admin/posts?filter[created_at]=2026-11-23..2026-11-29'],
        ]);
        expect(links(render(<ChartWidget data={plotted} withData />).container)).toEqual([
            ['9', '/admin/posts?tab=all'],
        ]);
    });
});
