// @vitest-environment jsdom
import { followVersion } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type Component, type FunctionalComponent } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';
import { after } from '@/test/after';
import ErrorBoundary from '@/components/error-boundary.vue';
import Suspense from '@/components/suspense.vue';
import AppLayout from '@/layouts/app-layout.vue';
import { lazyPart } from '@/lib/lazy';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    Head: () => null,
    usePage: () => page,
}));

function open(url: string) {
    showPage(url, {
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
    });
}

beforeEach(() => {
    open('/admin/posts');
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.restoreAllMocks();
});

const Failing: FunctionalComponent<{ when: () => boolean }> = ({ when }) => {
    if (when()) throw new Error('no title');
    return h('p', 'The posts');
};
Failing.props = ['when'];

// As Inertia tells of a server that runs another version of the panel.
function update() {
    const detail = { url: new URL(window.location.href), versionChange: true };
    document.dispatchEvent(new CustomEvent('inertia:location', { detail, cancelable: true }));
}

describe("the page's boundary", () => {
    it('keeps the heading and the shell, and draws the page again on request', async () => {
        let fails = true;
        await render(() => h(AppLayout, { title: 'Posts' }, () => h(Failing, { when: () => fails })));
        expect(screen.getByRole('heading', { name: 'This page stopped working' })).toBeTruthy();
        expect(screen.getByRole('heading', { name: 'Posts' })).toBeTruthy();

        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(screen.getByRole('heading', { name: 'This page stopped working' })).toBeTruthy();

        fails = false;
        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(screen.getByText('The posts')).toBeTruthy();
    });

    it('starts anew on another page', async () => {
        const page = (fails: boolean) => h(AppLayout, { title: 'Posts' }, () => h(Failing, { when: () => fails }));
        const { rerender } = await render(() => page(true));
        open('/admin/posts/1');
        await rerender(() => page(false));
        expect(screen.getByText('The posts')).toBeTruthy();
    });
});

describe('a part whose code fails to load', () => {
    it('says so in its place, and loads again on request', async () => {
        const load = vi
            .fn<() => Promise<{ default: Component }>>()
            .mockRejectedValueOnce(new Error('offline'))
            .mockResolvedValue({ default: () => h('p', 'A chart') });
        const Chart = lazyPart(load);
        await render(() => [h(Suspense, () => h(Chart)), h('p', 'Beside it')]);
        expect((await screen.findByRole('alert')).textContent).toContain("This part didn't load.");
        expect(screen.getByText('Beside it')).toBeTruthy();

        await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('A chart')).toBeTruthy();
        expect(load).toHaveBeenCalledTimes(2);
    });

    it('offers to reload once the server has updated the panel', async () => {
        const stop = followVersion(vi.fn());
        const Chart = lazyPart(() => Promise.reject<{ default: Component }>(new Error('404')));
        await render(() => h(Suspense, () => h(Chart)));
        await screen.findByRole('button', { name: 'Try again' });
        update();
        expect(await screen.findByRole('button', { name: 'Reload page' })).toBeTruthy();
        expect(screen.getByRole('alert').textContent).toContain('The panel was updatedReload the page to go on.');
        expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();
        stop();
    });

    it('says nothing on a page that the user leaves, whose imports the browser cancels', async () => {
        vi.useFakeTimers();
        let cancel = () => {};
        const loading = new Promise<{ default: Component }>((_, reject) => {
            cancel = () => reject(new TypeError('Importing a module script failed.'));
        });
        const Table = lazyPart(() => loading);
        await render(() => h(Suspense, null, { default: () => h(Table), fallback: () => 'Loading' }));
        window.dispatchEvent(new Event('beforeunload'));
        cancel();
        await after(() => vi.advanceTimersByTimeAsync(9_000));
        expect(screen.queryByRole('alert')).toBeNull();
        expect(window.reportError).not.toHaveBeenCalled();

        // A download leaves the page where it is.
        await after(() => vi.advanceTimersByTimeAsync(1_000));
        expect(screen.getByRole('alert')).toBeTruthy();
    });

    it('leaves an error of the part itself to the boundary around it', async () => {
        await render(() =>
            h(ErrorBoundary, null, {
                default: () => h(Suspense, () => h(Failing, { when: () => true })),
                fallback: () => h('p', "The page's"),
            }),
        );
        expect(screen.getByText("The page's")).toBeTruthy();
        expect(screen.queryByRole('alert')).toBeNull();
    });
});
