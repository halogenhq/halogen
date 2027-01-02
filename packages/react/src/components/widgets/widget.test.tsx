// @vitest-environment jsdom
import type { VisitOptions } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Widgets } from '@/components/widgets/widget';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ props: {} as Record<string, unknown>, rescuedProps: [], liveProps: {} }));

// `<Deferred>` shows its fallback for a widget whose data hasn't come, as all but the one that `page` holds.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    Deferred: ({ data, fallback, children }: { data: string; fallback: ReactNode; children: ReactNode }) =>
        data in page.props ? children : fallback,
}));

beforeEach(() => {
    page.props = { panel: { locale: 'en', catalogUrl: english } };
    page.liveProps = {};
});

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

    it('leaves a widget that the open socket feeds without a poll', () => {
        const poll = { start: vi.fn(), stop: vi.fn(), destroy: vi.fn() };
        vi.spyOn(router, 'poll').mockReturnValue(poll as unknown as ReturnType<typeof router.poll>);
        page.liveProps = { 'widget:posts': {} };
        render(<Widgets widgets={[{ name: 'posts', component: 'StatsOverviewWidget', pollingInterval: 5000 }]} />);
        expect(poll.start).not.toHaveBeenCalled();
    });

    it.each(['StatsOverviewWidget', 'ChartWidget'])('shows the error that a %s holds in debug mode', (component) => {
        page.props['widget:posts'] = { widgetError: 'no such column: views' };
        render(<Widgets widgets={[{ name: 'posts', component }]} />);
        expect(screen.getByRole('alert').textContent).toContain('no such column: views');
        expect(screen.getByRole('button', { name: 'Try again' })).toBeTruthy();
    });
});
