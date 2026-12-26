// @vitest-environment jsdom
import { type Chart } from '@halogenhq/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { ChartWidget } from '@/components/widgets/chart';
import { page } from '@/test/page';
import { render } from '@/test/render';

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
        const { container } = render(() => () => h(ChartWidget, { data: weekly, size: 'compact' }));
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });
});
