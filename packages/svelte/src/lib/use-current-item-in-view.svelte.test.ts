// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useCurrentItemInView } from '@/lib/use-current-item-in-view.svelte';
import { run } from '@/test/render';

// jsdom lays nothing out, so the item takes its place from the test, which delivers the observer's report as a browser
// does once it has laid the sidebar out.
let report = () => {};

beforeEach(() => {
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(callback: () => void) {
                report = callback;
            }
            observe() {}
            disconnect() {}
        },
    );
});

afterEach(() => void vi.unstubAllGlobals());

const place = (element: HTMLElement, top: number, height: number) =>
    void (element.getBoundingClientRect = () => ({ top, bottom: top + height, height }) as DOMRect);

function scrolled(top: number) {
    document.body.innerHTML =
        '<div data-sidebar="content"><nav><a href="/admin/posts" aria-current="page">Posts</a></nav></div>';
    const [scroller, nav, item] = document.body.querySelectorAll<HTMLElement>('div, nav, a');
    place(scroller, 100, 400);
    place(item, top, 40);
    run(() =>
        useCurrentItemInView(
            () => nav,
            () => '/admin/posts',
        ),
    );
    report();
    return scroller.scrollTop;
}

describe('useCurrentItemInView', () => {
    it("centres the current page's item that the sidebar holds out of view", () => {
        expect(scrolled(700)).toBe(700 + 20 - 100 - 200);
    });

    it('leaves the sidebar alone while the item shows', () => {
        expect(scrolled(300)).toBe(0);
    });
});
