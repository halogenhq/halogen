import { showsRequiredMark, type FieldBase, type FieldComponent, type Select } from '@halogenhq/core';
import { getContext } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// A row of filters names each control inside its box, in place of the line above it.
export const LABELS_INSIDE = Symbol('halogen-labels-inside');

// Whether a control draws its own label, which it does for a label alone: a mark, a hint or a slot beside it needs the
// line of `FieldHeading`.
export function useLabelInside(component: () => FieldBase): Current<boolean> {
    const isInside = getContext<boolean | undefined>(LABELS_INSIDE) ?? false;
    return {
        get current() {
            const field = component();
            const { hint, hintHtml, hintIcon, hiddenLabel, hintActions, afterLabel } = field;
            const isBare =
                !hint && !hintHtml && !hintIcon && !hiddenLabel && !hintActions?.length && !afterLabel?.length;
            return isInside && isBare && !showsRequiredMark(field);
        },
    };
}

// A select's chips take the start of its box, and a prefix the place before it.
export function hasRoomForLabel({ prefix, prefixIcon, suffix, suffixIcon, ...select }: Select): boolean {
    const hasChips =
        select.multiple && (select.relationship || select.searchResults || select.searchable || select.reorderable);
    return !prefix && !prefixIcon && !suffix && !suffixIcon && !hasChips;
}

// Whether a field that loads its control leaves its label to it.
export function useControlLabelInside(component: () => FieldComponent): Current<boolean> {
    const isInside = useLabelInside(component);
    return {
        get current() {
            const field = component();
            if (field.component === 'Select') return isInside.current && hasRoomForLabel(field);
            return isInside.current && field.component === 'DateTimePicker' && !field.native;
        },
    };
}

// Puts what follows a fieldset's legend on the legend's line. A float takes the legend out of the fieldset's edge and
// into its content.
export const LEGEND_ROW = 'flex-row flex-wrap items-center gap-x-4 gap-y-2 [&>legend]:float-left [&>legend]:mb-0';

export const ASTERISK = '*';

export const MARK = 'text-sm leading-none font-medium text-destructive';
