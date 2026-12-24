import { cellState, type Color, type ResourceRecord, type SelectColumn } from '@halogenhq/core';

// A cell's trigger is as narrow as its value, so its popup takes its options' width: at least the trigger's, at most the
// room beside it, where a long label ends in an ellipsis.
export const POPUP = 'w-max min-w-(--anchor-width) max-w-(--available-width)';

// What a cleared choice reads as, unless the column has a placeholder of its own.
const DASH = '—';

// What both kinds of a select's cell read of their column and their value. The empty string stands for no choice.
export function useChoice(cell: () => { column: SelectColumn; value: unknown; record: ResourceRecord }) {
    const chosen = $derived.by(() => {
        const { value } = cell();
        return value === null || value === undefined ? '' : String(value);
    });
    // A choice that the user makes shows before the server colors it, so a swatch leaves with the value that it came
    // with.
    let served: { state: ReturnType<typeof cellState>; chosen: string } | undefined;
    const swatch = $derived.by((): Color | undefined => {
        const state = cellState(cell().record, cell().column.name);
        if (!served || served.state !== state) served = { state, chosen };
        return chosen === served.chosen ? (state?.color ?? undefined) : undefined;
    });
    return {
        get chosen() {
            return chosen;
        },
        get placeholder() {
            return cell().column.placeholder ?? DASH;
        },
        get clearable() {
            const { column } = cell();
            return column.nullable === true && column.withoutSelectablePlaceholder !== true;
        },
        get swatch() {
            return swatch;
        },
    };
}
