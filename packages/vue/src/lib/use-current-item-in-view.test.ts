// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, ref } from 'vue';
import { useCurrentItemInView } from '@/lib/use-current-item-in-view';
import { render } from '@/test/render';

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

const at = (top: number, height: number) => (element: unknown) => {
    if (element instanceof HTMLElement)
        element.getBoundingClientRect = () => ({ top, bottom: top + height, height }) as DOMRect;
};

function scrolled(top: number) {
    const { container } = render(() => {
        const nav = ref<HTMLElement | null>(null);
        useCurrentItemInView(nav, '/admin/posts');
        return () =>
            h('div', { 'data-sidebar': 'content', ref: at(100, 400) }, [
                h('nav', { ref: nav }, [
                    h('a', { href: '/admin/posts', 'aria-current': 'page', ref: at(top, 40) }, 'Posts'),
                ]),
            ]);
    });
    report();
    return container.querySelector('[data-sidebar="content"]')!.scrollTop;
}

describe('useCurrentItemInView', () => {
    it("centres the current page's item that the sidebar holds out of view", () => {
        expect(scrolled(700)).toBe(700 + 20 - 100 - 200);
    });

    it('leaves the sidebar alone while the item shows', () => {
        expect(scrolled(300)).toBe(0);
    });
});
