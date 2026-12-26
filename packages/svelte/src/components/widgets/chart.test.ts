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

describe('ChartWidget', () => {
    it('holds the height that the chart takes', async () => {
        const { container } = mount(() => part(ChartWidget, { data: weekly, size: 'compact' }));
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });
});
