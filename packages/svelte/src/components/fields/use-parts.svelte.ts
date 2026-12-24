import { balancedColumns } from '@halogenhq/core/grid';
import type { Current } from '@/lib/use-snapshot.svelte';

type Parts = { columns: number | null };

// Wrapped buttons have different padding and borders. Retry the joined layout when the field changes width, since a font
// or a different set of labels can invalidate the previous measurement. Parted, the buttons then take balanced rows,
// measured as they wrap, so that none is left alone on the last.
export function useParts(group: () => HTMLElement | null, joins: () => boolean): Current<Parts | null> {
    let parts = $state.raw<Parts | null>(null);
    $effect(() => {
        const element = group();
        const field = element?.parentElement;
        const current = parts;
        if (!joins() || !element || !field) return;
        const width = field.clientWidth;
        const measure = () => {
            if (!current) {
                if (element.scrollWidth > field.clientWidth) parts = { columns: null };
            } else if (field.clientWidth !== width) parts = null;
            else if (current.columns === null) {
                const widths = [...element.children].map((button) => button.getBoundingClientRect().width);
                const gap = parseFloat(getComputedStyle(element).columnGap) || 0;
                const columns = balancedColumns(widths, gap, field.clientWidth);
                if (columns) parts = { columns };
            }
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(field);
        if (!current) observer.observe(element);
        return () => observer.disconnect();
    });
    return {
        get current() {
            return joins() ? parts : null;
        },
    };
}
