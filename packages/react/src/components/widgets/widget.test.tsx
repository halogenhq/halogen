// @vitest-environment jsdom
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../../crates/halogen/resources/lang/en.json';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { Widgets } from '@/components/widgets/widget';

// The widget's data never comes, so `<Deferred>` shows its fallback without a page.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en' }, translations } }),
    Deferred: ({ fallback }: { fallback: ReactNode }) => fallback,
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function fire(name: 'start' | 'finish', method: string) {
    act(() => {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
    });
}

describe('Widgets', () => {
    it("pauses a widget's poll while a save is in flight, and skips a tick that a save beat", () => {
        const poll = { start: vi.fn(), stop: vi.fn(), destroy: vi.fn() };
        const spy = vi.spyOn(router, 'poll').mockReturnValue(poll as unknown as ReturnType<typeof router.poll>);
        render(<Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', pollingInterval: 5000 }]} />);

        const [interval, request] = spy.mock.calls[0];
        const options = (typeof request === 'function' ? request() : request) as VisitOptions;
        expect(interval).toBe(5000);
        expect(options.only).toEqual(['widget:posts']);
        expect(poll.start).toHaveBeenCalledTimes(1);
        expect(options.onBefore?.({} as never)).toBe(true);

        fire('start', 'patch');
        expect(poll.stop).toHaveBeenCalledTimes(1);
        expect(options.onBefore?.({} as never)).toBe(false);

        fire('finish', 'patch');
        expect(poll.start).toHaveBeenCalledTimes(2);
        expect(options.onBefore?.({} as never)).toBe(true);
    });
});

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
        expect(screen.getByText('Fees').nextSibling?.textContent).toBe(
            new Intl.NumberFormat(undefined, { style: 'currency', currency: 'VND' }).format(0),
        );
        expect(screen.getByText('Highest fee').nextSibling?.textContent).toBe('—');
    });
});
