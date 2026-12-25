// @vitest-environment jsdom
import { followVersion } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ErrorBoundary } from '@/components/error-boundary';
import { Suspense } from '@/components/suspense';
import AppLayout from '@/layouts/app-layout';
import { lazyExport } from '@/lib/lazy';
import { PanelProvider } from '@/lib/panel-context';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    Head: () => null,
    usePage: vi.fn(),
}));

function open(url: string) {
    vi.mocked(usePage).mockReturnValue({
        component: 'Halogen/Resources/Index',
        url,
        props: {
            panel: {
                path: '/admin',
                locale: 'en',
                catalogUrl: english,
                brandName: 'The Forge',
                navigation: [],
                withoutNavigation: true,
                withoutTopbar: true,
                sidebar: { collapsible: 'none' },
            },
            auth: { user: null },
        },
    } as unknown as ReturnType<typeof usePage>);
}

beforeEach(() => {
    open('/admin/posts');
    vi.spyOn(console, 'error').mockImplementation(() => {});
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.restoreAllMocks();
});

function Failing({ when }: { when: () => boolean }) {
    if (when()) throw new Error('no title');
    return <p>The posts</p>;
}

// As Inertia tells of a server that runs another version of the panel.
function update() {
    const detail = { url: new URL(window.location.href), versionChange: true };
    document.dispatchEvent(new CustomEvent('inertia:location', { detail, cancelable: true }));
}

describe("the page's boundary", () => {
    it('keeps the heading and the shell, and draws the page again on request', () => {
        let fails = true;
        render(
            <AppLayout title="Posts">
                <Failing when={() => fails} />
            </AppLayout>,
        );
        expect(screen.getByRole('heading', { name: 'This page stopped working' })).toBeTruthy();
        expect(screen.getByRole('heading', { name: 'Posts' })).toBeTruthy();

        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(screen.getByRole('heading', { name: 'This page stopped working' })).toBeTruthy();

        fails = false;
        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(screen.getByText('The posts')).toBeTruthy();
    });

    it('starts anew on another page', () => {
        const page = (fails: boolean) => (
            <AppLayout title="Posts">
                <Failing when={() => fails} />
            </AppLayout>
        );
        const { rerender } = render(page(true));
        open('/admin/posts/1');
        rerender(page(false));
        expect(screen.getByText('The posts')).toBeTruthy();
    });
});

describe('a part whose code fails to load', () => {
    it('says so in its place, and loads again on request', async () => {
        const load = vi
            .fn<() => Promise<{ Chart: () => ReactNode }>>()
            .mockRejectedValueOnce(new Error('offline'))
            .mockResolvedValue({ Chart: () => <p>A chart</p> });
        const Chart = lazyExport(load, 'Chart');
        render(
            <PanelProvider>
                <Suspense>
                    <Chart />
                </Suspense>
                <p>Beside it</p>
            </PanelProvider>,
        );
        expect((await screen.findByRole('alert')).textContent).toContain("This part didn't load.");
        expect(screen.getByText('Beside it')).toBeTruthy();

        fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('A chart')).toBeTruthy();
        expect(load).toHaveBeenCalledTimes(2);
    });

    it('offers to reload once the server has updated the panel', async () => {
        const stop = followVersion(vi.fn());
        const Chart = lazyExport(() => Promise.reject<{ Chart: () => ReactNode }>(new Error('404')), 'Chart');
        render(
            <PanelProvider>
                <Suspense>
                    <Chart />
                </Suspense>
            </PanelProvider>,
        );
        await screen.findByRole('button', { name: 'Try again' });
        act(update);
        expect(screen.getByRole('alert').textContent).toContain('The panel was updatedReload the page to go on.');
        expect(screen.getByRole('button', { name: 'Reload page' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
        stop();
    });

    it('says nothing on a page that the user leaves, whose imports the browser cancels', async () => {
        vi.useFakeTimers();
        let cancel = () => {};
        const loading = new Promise<{ Table: () => ReactNode }>((_, reject) => {
            cancel = () => reject(new TypeError('Importing a module script failed.'));
        });
        const Table = lazyExport(() => loading, 'Table');
        render(
            <PanelProvider>
                <Suspense fallback="Loading">
                    <Table />
                </Suspense>
            </PanelProvider>,
        );
        window.dispatchEvent(new Event('beforeunload'));
        cancel();
        await act(() => vi.advanceTimersByTimeAsync(9_000));
        expect(screen.queryByRole('alert')).toBeNull();
        expect(window.reportError).not.toHaveBeenCalled();

        // A download leaves the page where it is.
        await act(() => vi.advanceTimersByTimeAsync(1_000));
        expect(screen.getByRole('alert')).toBeTruthy();
    });

    it('leaves an error of the part itself to the boundary around it', () => {
        render(
            <ErrorBoundary fallback={() => <p>The page's</p>}>
                <PanelProvider>
                    <Suspense>
                        <Failing when={() => true} />
                    </Suspense>
                </PanelProvider>
            </ErrorBoundary>,
        );
        expect(screen.getByText("The page's")).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
    });
});
