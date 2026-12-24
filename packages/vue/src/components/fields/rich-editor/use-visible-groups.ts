import { visibleGroups } from '@halogenhq/core/rich-editor';
import { ref, watch, type Ref } from 'vue';

// How many of the toolbar's groups show. The overflow menu takes the room of a tool. Each group's width is measured
// while it shows, and every group shows before the first measure.
export function useVisibleGroups(toolbar: () => HTMLElement | null, count: () => number): Ref<number> {
    const visible = ref(count());
    const widths: number[] = [];
    let menu = 0;
    watch(
        [toolbar, count],
        ([element, total], _, onCleanup) => {
            if (!element) return;
            const measure = () => {
                for (const group of element.querySelectorAll<HTMLElement>(':scope > [data-group]:not([hidden])')) {
                    widths[Number(group.dataset.group)] = group.getBoundingClientRect().width;
                }
                const style = getComputedStyle(element);
                const room =
                    element.clientWidth -
                    (parseFloat(style.paddingInlineStart) || 0) -
                    (parseFloat(style.paddingInlineEnd) || 0);
                const sizes = Array.from({ length: total }, (_, index) => widths[index] ?? 0);
                // A group that is hidden has no button to go by, so the last width that was seen stands.
                const more =
                    element.querySelector(':scope > :not([data-group]) button') ?? element.querySelector('button');
                menu = more?.getBoundingClientRect().width || menu;
                visible.value = visibleGroups(sizes, room, menu);
            };
            const observer = new ResizeObserver(measure);
            observer.observe(element);
            measure();
            onCleanup(() => observer.disconnect());
        },
        { immediate: true, flush: 'post' },
    );
    return visible;
}
