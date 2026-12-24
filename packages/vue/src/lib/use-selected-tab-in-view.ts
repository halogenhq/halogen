import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// The fade over each edge of a row that scrolls, in pixels, which would cover a tab that ends under it.
const FADE = 24;

// UI SDK's tabs scroll a tab into view as it becomes the selected one, but not the tab selected as the list mounts,
// which happens on each visit that a tab starts: the row would open at its start, with that tab past its end. This
// centres it in `row`, the element that scrolls, without scrolling the page: as the observer first sees the row, and
// again while its tabs resize, as a deferred badge widens them.
export function useSelectedTabInView(row: MaybeRefOrGetter<HTMLElement | null>, selected: MaybeRefOrGetter<unknown>) {
    watchPostEffect((onCleanup) => {
        const element = toValue(row);
        toValue(selected);
        if (!element) return;
        const resized = new ResizeObserver(() => {
            const tab = element.querySelector('[aria-selected="true"]');
            if (!tab) return;
            const view = element.getBoundingClientRect();
            const box = tab.getBoundingClientRect();
            if (box.left < view.left + FADE || box.right > view.right - FADE) {
                element.scrollBy({ left: box.left + box.width / 2 - view.left - view.width / 2 });
            }
        });
        resized.observe(element);
        for (const tab of element.querySelectorAll('[role="tab"]')) resized.observe(tab);
        onCleanup(() => resized.disconnect());
    });
}
