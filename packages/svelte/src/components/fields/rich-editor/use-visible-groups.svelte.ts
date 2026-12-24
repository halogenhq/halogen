import { visibleGroups } from '@halogenhq/core/rich-editor';
import { untrack } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// How many of the groups show of the toolbar that `hold` is attached to. The overflow menu takes the room of a tool.
// Each group's width is measured while it shows, and every group shows before the first measure.
export function useVisibleGroups(
    count: () => number,
): Current<number> & { hold: (toolbar: HTMLElement) => () => void } {
    let visible = $state(untrack(count));
    const widths: number[] = [];
    let menu = 0;
    return {
        get current() {
            return visible;
        },
        hold(toolbar) {
            const total = count();
            const measure = () => {
                for (const group of toolbar.querySelectorAll<HTMLElement>(':scope > [data-group]:not([hidden])')) {
                    widths[Number(group.dataset.group)] = group.getBoundingClientRect().width;
                }
                const style = getComputedStyle(toolbar);
                const room =
                    toolbar.clientWidth -
                    (parseFloat(style.paddingInlineStart) || 0) -
                    (parseFloat(style.paddingInlineEnd) || 0);
                const sizes = Array.from({ length: total }, (_, index) => widths[index] ?? 0);
                // A group that is hidden has no button to go by, so the last width that was seen stands.
                const more =
                    toolbar.querySelector(':scope > :not([data-group]) button') ?? toolbar.querySelector('button');
                menu = more?.getBoundingClientRect().width || menu;
                visible = visibleGroups(sizes, room, menu);
            };
            const observer = new ResizeObserver(measure);
            observer.observe(toolbar);
            measure();
            return () => observer.disconnect();
        },
    };
}
