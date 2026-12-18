// @vitest-environment jsdom
import { cleanup, render } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';

// jsdom lays nothing out, so a row takes its size and its tabs their places from the test.
const scrollBy = vi.fn();

afterEach(() => {
    cleanup();
    scrollBy.mockReset();
});

const rect = (left: number, width: number) => ({ left, right: left + width, width }) as DOMRect;

// A row 390 px wide that scrolls 600 px of tabs, with the selected one where `at` puts it.
function Row({ selected, at, scrolls = true }: { selected: string; at: number; scrolls?: boolean }) {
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
                        if (element) element.getBoundingClientRect = () => rect(tab === selected ? at : 0, 100);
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
        render(<Row selected="seo" at={440} />);
        expect(scrollBy).toHaveBeenCalledOnce();
        expect(scrollBy).toHaveBeenCalledWith({ left: 440 + 50 - 195 });
    });

    it('brings back a selected tab that the row scrolled past its start', () => {
        render(<Row selected="view" at={-80} />);
        expect(scrollBy).toHaveBeenCalledWith({ left: -80 + 50 - 195 });
    });

    it('leaves a row alone when its selected tab shows, or when it fits', () => {
        render(<Row selected="edit" at={120} />);
        cleanup();
        render(<Row selected="seo" at={440} scrolls={false} />);
        expect(scrollBy).not.toHaveBeenCalled();
    });
});
