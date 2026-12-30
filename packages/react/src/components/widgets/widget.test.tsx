// @vitest-environment jsdom
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';
import { Widgets } from '@/components/widgets/widget';
import { english } from '@/test/catalog';

// `<Deferred>` shows its fallback for a widget whose data hasn't come.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en', catalogUrl: english } }, rescuedProps: [] }),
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
    it("stops a widget's poll while a save is in flight, and cancels the reload that the save overtakes", () => {
        const poll = { start: vi.fn(), stop: vi.fn(), destroy: vi.fn() };
        const cancel = vi.fn();
        const spy = vi.spyOn(router, 'poll').mockReturnValue(poll as unknown as ReturnType<typeof router.poll>);
        render(<Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', pollingInterval: 5000 }]} />);

        const [interval, request, { mode }] = spy.mock.calls[0] as Required<Parameters<typeof router.poll>>;
        const options = (typeof request === 'function' ? request() : request) as VisitOptions;
        expect(interval).toBe(5000);
        expect(mode, 'one reload at a time').toBe('rest');
        expect(options.only).toEqual(['widget:posts']);
        expect(poll.start).toHaveBeenCalledTimes(1);
        options.onCancelToken?.({ cancel });

        fire('start', 'patch');
        expect(poll.stop).toHaveBeenCalledTimes(1);
        expect(cancel).toHaveBeenCalled();
        options.onFinish?.({} as never);

        fire('finish', 'patch');
        expect(poll.start).toHaveBeenCalledTimes(2);
    });

    it('leaves a widget out of a grid narrower than the container size from which it shows', () => {
        const { container } = render(
            <Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', visibleFrom: '3xl' }]} />,
        );
        expect(container.querySelector('[data-slot="grid-container"].\\@container')).not.toBeNull();
        expect(container.querySelector('.\\@max-3xl\\:hidden')).not.toBeNull();
    });

    it('gives a row to a widget that it would hold alone, as the last of three on a page', () => {
        const { container } = render(
            <Widgets
                widgets={['first', 'second', 'third'].map((name) => ({ name, component: 'StatsOverviewWidget' }))}
            />,
        );
        const cells = [...container.querySelectorAll<HTMLElement>('[data-halogen-widget]')].map(
            (widget) => widget.parentElement!,
        );
        // From md, two to a row; the third spans its row as at the default size, so it takes no md column of its own.
        expect(cells.map((cell) => cell.style.getPropertyValue('--grid-column-md'))).toEqual([
            'span 1 / span 1',
            'span 1 / span 1',
            '',
        ]);
        expect(cells[2].style.getPropertyValue('--grid-column')).toBe('1 / -1');
    });
});

const figureOf = (label: string) =>
    screen.getByText(label).closest('[data-halogen-stat]')!.querySelector<HTMLElement>('[role="definition"]')!;

describe('StatsOverviewWidget', () => {
    it('puts the sparklines of a row all beside their figures, or all under them where one figure is long', () => {
        const directions = (value: string) => {
            const stats = [
                { label: 'Revenue', value, chart: [1, 3, 2] },
                { label: 'Orders', value: 92, chart: [2, 1] },
            ];
            render(<StatsOverviewWidget data={{ stats }} />);
            const drawn = stats.map(({ label }) => figureOf(label).classList.contains('flex-col'));
            cleanup();
            return drawn;
        };
        expect(directions('$19,523.00')).toEqual([false, false]);
        expect(directions('$1,119,523.00')).toEqual([true, true]);
    });

    it('keeps the ring of a range picker inside its narrow cell', async () => {
        render(
            <StatsOverviewWidget
                name="audience"
                prop="widget:audience"
                data={{ stats: [{ label: 'Orders', value: 12, range: '30d', ranges: ['30d', 'mtd'] }] }}
            />,
        );
        expect((await screen.findByRole('combobox')).closest('[class~="-me-0.75"]')).toBeTruthy();
    });
});
