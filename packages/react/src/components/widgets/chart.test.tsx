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

describe('ChartWidget', () => {
    it('holds the height that the chart takes', () => {
        const { container } = render(<ChartWidget data={weekly} size="compact" />);
        expect(container.querySelector<HTMLElement>('[style*="block-size"]')!.style.blockSize).toBe('160px');
    });
});
