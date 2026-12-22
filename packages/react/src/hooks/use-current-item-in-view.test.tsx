// @vitest-environment jsdom
import { cleanup, render } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useCurrentItemInView } from '@/hooks/use-current-item-in-view';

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

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const rect = (top: number, height: number) => ({ top, bottom: top + height, height }) as DOMRect;

function Nav({ top }: { top: number }) {
    const nav = useCurrentItemInView('/admin/posts');
    return (
        <div
            data-sidebar="content"
            ref={(element) => {
                if (element) element.getBoundingClientRect = () => rect(100, 400);
            }}
        >
            <nav ref={nav}>
                <a
                    href="/admin/posts"
                    aria-current="page"
                    ref={(element) => {
                        if (element) element.getBoundingClientRect = () => rect(top, 40);
                    }}
                >
                    Posts
                </a>
            </nav>
        </div>
    );
}

function scrolled(top: number) {
    const { container } = render(<Nav top={top} />);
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
