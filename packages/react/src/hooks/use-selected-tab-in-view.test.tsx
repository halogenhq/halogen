// @vitest-environment jsdom
import { cleanup, render } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';

// jsdom lays nothing out, so a row takes its size and its selected tab its place from the test, which moves the tab as
// a deferred badge would.
const scrollBy = vi.fn();
const selectedTab = { left: 0 };

afterEach(() => {
    cleanup();
    scrollBy.mockReset();
    vi.unstubAllGlobals();
});

const rect = (left: number, width: number) => ({ left, right: left + width, width }) as DOMRect;

// A row 390 px wide that scrolls 600 px of tabs.
function Row({ selected, scrolls = true }: { selected: string; scrolls?: boolean }) {
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useSelectedTabInView(row, selected);
    return (
        <div
            role="tablist"
            ref={(element) => {
                if (!element) return;
                Object.defineProperty(element, 'clientWidth', { value: 390, configurable: true });
                Object.defineProperty(element, 'scrollWidth', { value: scrolls ? 600 : 390, configurable: true });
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
        expect(scrollBy).toHaveBeenCalledOnce();
        expect(scrollBy).toHaveBeenCalledWith({ left: 440 + 50 - 195 });
    });

    it('brings back a selected tab that the row scrolled past its start', () => {
        selectedTab.left = -80;
        render(<Row selected="view" />);
        expect(scrollBy).toHaveBeenCalledWith({ left: -80 + 50 - 195 });
    });

    it('leaves a row alone when its selected tab shows, or when it fits', () => {
        selectedTab.left = 120;
        render(<Row selected="edit" />);
        cleanup();
        selectedTab.left = 440;
        render(<Row selected="seo" scrolls={false} />);
        expect(scrollBy).not.toHaveBeenCalled();
    });

    it('centres it again once a deferred badge pushes it out of the row', () => {
        const resized: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(callback: () => void) {
                    resized.push(callback);
                }
                observe() {}
                disconnect() {}
            },
        );
        selectedTab.left = 270;
        render(<Row selected="seo" />);
        expect(scrollBy).not.toHaveBeenCalled();
        selectedTab.left = 300;
        resized.forEach((callback) => callback());
        expect(scrollBy).toHaveBeenCalledWith({ left: 300 + 50 - 195 });
    });
});
