import { cellState, type Color, type ResourceRecord, type SelectColumn } from '@halogenhq/core';
import { computed, type ComputedRef } from 'vue';

// A cell's trigger is as narrow as its value, so its popup takes its options' width: at least the trigger's, at most the
// room beside it, where a long label ends in an ellipsis.
export const POPUP = 'w-max min-w-(--anchor-width) max-w-(--available-width)';

// What a cleared choice reads as, unless the column has a placeholder of its own.
const DASH = '—';

// What both kinds of a select's cell read of their column and their value. The empty string stands for no choice.
export function useChoice(cell: () => { column: SelectColumn; value: unknown; record: ResourceRecord }) {
    const chosen = computed(() => {
        const { value } = cell();
        return value === null || value === undefined ? '' : String(value);
    });
    return {
        chosen,
        placeholder: computed(() => cell().column.placeholder ?? DASH),
        clearable: computed(
            () => cell().column.nullable === true && cell().column.withoutSelectablePlaceholder !== true,
        ),
        swatch: useSwatch(() => cellState(cell().record, cell().column.name), chosen),
    };
}

// A choice that the user makes shows before the server colors it, so a swatch leaves with the value that it came with.
function useSwatch(state: () => ReturnType<typeof cellState>, chosen: ComputedRef<string>) {
    type Served = { state: ReturnType<typeof cellState>; chosen: string };
    const served = computed<Served>((previous) => {
        const now = { state: state(), chosen: chosen.value };
        return previous && previous.state === now.state ? previous : now;
    });
    return computed<Color | undefined>(() =>
        chosen.value === served.value.chosen ? (served.value.state?.color ?? undefined) : undefined,
    );
}
