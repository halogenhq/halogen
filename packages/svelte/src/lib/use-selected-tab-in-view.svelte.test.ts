// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view.svelte';
import { run } from '@/test/render';

// jsdom lays nothing out, so a row takes its size and its selected tab its place from the test, which moves the tab as
// a deferred badge would, and delivers the observer's reports as a browser does: once as it first sees the row, then
// on each resize.
const scrollBy = vi.fn();
const selectedTab = { left: 0 };
let observers: (() => void)[] = [];
const report = () => observers.forEach((observer) => observer());

beforeEach(() => {
    observers = [];
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(callback: () => void) {
                observers.push(callback);
            }
            observe() {}
            disconnect() {}
        },
    );
});

afterEach(() => {
    scrollBy.mockReset();
    vi.unstubAllGlobals();
});

const rect = (left: number, width: number) => ({ left, right: left + width, width }) as DOMRect;

// A row 390 px wide of three tabs.
function show(selected: string, left: number) {
    selectedTab.left = left;
    const row = document.createElement('div');
    row.innerHTML = ['view', 'edit', 'seo']
        .map((tab) => `<button role="tab" aria-selected="${tab === selected}">${tab}</button>`)
        .join('');
    row.getBoundingClientRect = () => rect(0, 390);
    row.scrollBy = scrollBy;
    row.querySelector('[aria-selected="true"]')!.getBoundingClientRect = () => rect(selectedTab.left, 100);
    run(() =>
        useSelectedTabInView(
            () => row,
            () => selected,
        ),
    );
    report();
}

describe('useSelectedTabInView', () => {
    it.each([
        ['mounts past the end of its row', 'seo', 440],
        ['scrolled past its start', 'view', -80],
        ["ends under the fade over the row's edge", 'seo', 280],
    ])('centres a selected tab that %s', (_, selected, left) => {
        show(selected, left);
        expect(scrollBy).toHaveBeenCalledExactlyOnceWith({ left: left + 50 - 195 });
    });

    it('leaves the row alone while its selected tab shows', () => {
        show('edit', 120);
        expect(scrollBy).not.toHaveBeenCalled();
    });

    it('centres it again once a deferred badge pushes it out of the row', () => {
        show('seo', 260);
        expect(scrollBy).not.toHaveBeenCalled();
        selectedTab.left = 300;
        report();
        expect(scrollBy).toHaveBeenCalledWith({ left: 300 + 50 - 195 });
    });
});
