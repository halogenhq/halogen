import { fittingTools } from '@halogenhq/core/rich-editor';
import { untrack } from 'svelte';

// How many of the groups show of the toolbar that `hold` is attached to, or else how many tools of the first. The
// overflow menu takes the room of a tool. Each group's width is measured while it shows whole, and every group shows
// before the first measure.
export function useFittingTools(count: () => number) {
    let visible = $state(untrack(count));
    let tools = $state(0);
    const widths: number[] = [];
    let toolWidths: number[] = [];
    let menu = 0;
    return {
        get visible() {
            return visible;
        },
        get tools() {
            return tools;
        },
        hold(toolbar: HTMLElement) {
            const total = count();
            const measure = () => {
                for (const group of toolbar.querySelectorAll<HTMLElement>(
                    ':scope > [data-group]:not([hidden], [data-part])',
                )) {
                    widths[Number(group.dataset.group)] = group.getBoundingClientRect().width;
                    if (group.dataset.group === '0')
                        toolWidths = [...group.querySelectorAll('button')].map(
                            (tool) => tool.getBoundingClientRect().width,
                        );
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
                const fitting = fittingTools(sizes, toolWidths, room, menu);
                visible = fitting.groups;
                tools = fitting.tools;
            };
            const observer = new ResizeObserver(measure);
            observer.observe(toolbar);
            measure();
            return () => observer.disconnect();
        },
    };
}
