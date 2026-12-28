// @vitest-environment jsdom
import { type Chart } from '@halogenhq/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { draw as mount } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import ChartWidget from '@/components/widgets/chart.svelte';
import { page } from '@/test/page.svelte';

const { panel } = page.props;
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
    it('holds the height that the chart takes', async () => {
        const { container } = mount(() => part(ChartWidget, { data: weekly, size: 'compact' }));
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });

    it('links the values in its table to the records behind them', () => {
        expect(links(mount(() => part(ChartWidget, { data: linked, withData: true })).container)).toEqual([
            ['3', '/admin/posts?filter[created_at]=2026-11-23..2026-11-29'],
        ]);
        expect(links(mount(() => part(ChartWidget, { data: plotted, withData: true })).container)).toEqual([
            ['9', '/admin/posts?tab=all'],
        ]);
    });
});
