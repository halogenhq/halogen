// @vitest-environment jsdom
import { cleanup, render } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';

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
    cleanup();
    scrollBy.mockReset();
    vi.unstubAllGlobals();
});

const rect = (left: number, width: number) => ({ left, right: left + width, width }) as DOMRect;

// A row 390 px wide of three tabs.
function Row({ selected }: { selected: string }) {
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useSelectedTabInView(row, selected);
    return (
        <div
            role="tablist"
            ref={(element) => {
                if (!element) return;
                element.getBoundingClientRect = () => rect(0, 390);
                element.scrollBy = scrollBy;
                setRow(element);
            }}
        >
            {['view', 'edit', 'seo'].map((tab) => (
                <button
                    key={tab}
                    role="tab"
                    aria-selected={tab === selected}
                    ref={(element) => {
                        if (element)
                            element.getBoundingClientRect = () => rect(tab === selected ? selectedTab.left : 0, 100);
                    }}
                >
                    {tab}
                </button>
            ))}
        </div>
    );
}

describe('useSelectedTabInView', () => {
    it('centres the selected tab that a visit mounts past the end of its row', () => {
        selectedTab.left = 440;
        render(<Row selected="seo" />);
        report();
        expect(scrollBy).toHaveBeenCalledOnce();
        expect(scrollBy).toHaveBeenCalledWith({ left: 440 + 50 - 195 });
    });

    it('brings back a selected tab that the row scrolled past its start', () => {
        selectedTab.left = -80;
        render(<Row selected="view" />);
        report();
        expect(scrollBy).toHaveBeenCalledWith({ left: -80 + 50 - 195 });
    });

    it("centres a selected tab that ends under the fade over the row's edge", () => {
        selectedTab.left = 280;
        render(<Row selected="seo" />);
        report();
        expect(scrollBy).toHaveBeenCalledWith({ left: 280 + 50 - 195 });
    });

    it('leaves the row alone while its selected tab shows', () => {
        selectedTab.left = 120;
        render(<Row selected="edit" />);
        report();
        expect(scrollBy).not.toHaveBeenCalled();
    });

    it('centres it again once a deferred badge pushes it out of the row', () => {
        selectedTab.left = 260;
        render(<Row selected="seo" />);
        report();
        expect(scrollBy).not.toHaveBeenCalled();
        selectedTab.left = 300;
        report();
        expect(scrollBy).toHaveBeenCalledWith({ left: 300 + 50 - 195 });
    });
});
