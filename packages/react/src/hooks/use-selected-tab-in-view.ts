import { useLayoutEffect } from 'react';

// The fade over each edge of a row that scrolls, in pixels, which would cover a tab that ends under it.
const FADE = 24;

// UI SDK's tabs scroll a tab into view as it becomes the selected one, but not the tab selected as the list mounts,
// which happens on each visit that a tab starts: the row would open at its start, with that tab past its end. This
// centres it in `row`, the element that scrolls, without scrolling the page, as far as the row has tabs to scroll to: as the observer first sees the row, and
// again while its tabs resize, as a deferred badge widens them.
export function useSelectedTabInView(row: HTMLElement | null, selected: unknown) {
    useLayoutEffect(() => {
        if (!row) return;
        const resized = new ResizeObserver(() => {
            const tab = row.querySelector('[aria-selected="true"]');
            if (!tab) return;
            const view = row.getBoundingClientRect();
            const box = tab.getBoundingClientRect();
            if (box.left < view.left + FADE || box.right > view.right - FADE) {
                row.scrollBy({ left: box.left + box.width / 2 - view.left - view.width / 2 });
            }
        });
        resized.observe(row);
        for (const tab of row.querySelectorAll('[role="tab"]')) resized.observe(tab);
        return () => resized.disconnect();
    }, [row, selected]);
}
