import { balancedColumns } from '@halogenhq/core/grid';
import { computed, shallowRef, watch } from 'vue';

// Wrapped buttons have different padding and borders. Retry the joined layout when the field changes width, since a font
// or a different set of labels can invalidate the previous measurement. Parted, the buttons then take balanced rows,
// measured as they wrap, so that none is left alone on the last.
export function useParts(group: () => HTMLElement | undefined, joins: () => boolean) {
    const parts = shallowRef<{ columns: number | null } | null>(null);
    watch(
        [group, joins, parts],
        ([element, isJoining, current], _, onCleanup) => {
            const field = element?.parentElement;
            if (!isJoining || !element || !field) return;
            const width = field.clientWidth;
            const measure = () => {
                if (!current) {
                    if (element.scrollWidth > field.clientWidth) parts.value = { columns: null };
                } else if (field.clientWidth !== width) parts.value = null;
                else if (current.columns === null) {
                    const widths = [...element.children].map((button) => button.getBoundingClientRect().width);
                    const gap = parseFloat(getComputedStyle(element).columnGap) || 0;
                    const columns = balancedColumns(widths, gap, field.clientWidth);
                    if (columns) parts.value = { columns };
                }
            };
            measure();
            const observer = new ResizeObserver(measure);
            observer.observe(field);
            if (!current) observer.observe(element);
            onCleanup(() => observer.disconnect());
        },
        { flush: 'post', immediate: true },
    );
    return computed(() => (joins() ? parts.value : null));
}
