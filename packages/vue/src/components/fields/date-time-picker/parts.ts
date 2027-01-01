import type { DateTimePicker } from '@halogenhq/core';
import { MIDNIGHT, partsOf, wireOf, zoneNote, type Parts } from '@halogenhq/core/date-time';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed, inject, shallowRef, watch, type ComputedRef } from 'vue';
import { ZONE_CONTEXT } from '@/components/fields/zone-context';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

export function usePickerZone(component: () => DateTimePicker): ComputedRef<string> {
    const panelZone = useTimeZone();
    return computed(() => component().timezone ?? panelZone.value);
}

// A date picked without a time takes midnight, and a time picked without a date waits for one, unwritten.
export function usePickerParts(
    component: () => DateTimePicker,
    value: () => FormDataConvertible,
    onChange: (value: FormDataConvertible) => void,
    zone: () => string,
) {
    const wire = () => {
        const current = value();
        return typeof current === 'string' ? current : '';
    };
    let shown = wire();
    const parts = shallowRef(partsOf(shown, component(), zone()));

    // A value that the picker didn't write, such as a reset one, replaces what it shows.
    watch(wire, (next) => {
        if (next === shown) return;
        shown = next;
        parts.value = partsOf(next, component(), zone());
    });

    const change = (next: Parts) => {
        const written = wireOf(next, component(), zone(), shown);
        parts.value =
            next.date !== null && next.time === null && !component().withoutTime ? { ...next, time: MIDNIGHT } : next;
        if ((written ?? '') === shown) return;
        shown = written ?? '';
        onChange(written);
    };
    return { parts, change };
}

// The zone beside an input, unless the input's grid says it once for several.
export function useZoneNote(component: () => DateTimePicker, parts: () => Parts, zone: () => string, id: () => string) {
    const shared = inject(ZONE_CONTEXT, null);
    const locale = useFormattingLocale();
    return computed(() => {
        const offset = zoneNote(component(), parts(), zone(), locale.value);
        if (!offset) return { offset: null };
        if (shared?.value && shared.value.timezone === (component().timezone ?? null)) {
            return { offset: null, zoneId: shared.value.id };
        }
        return { offset, zoneId: `${id()}-time-zone` };
    });
}

export function calendarProps(component: DateTimePicker, zone: string) {
    return {
        min: component.minDate ?? undefined,
        max: component.maxDate ?? undefined,
        unavailable: component.disabledDates?.length ? component.disabledDates : undefined,
        weekStartsOn: component.firstDayOfWeek ?? undefined,
        closeOnSelect: true,
        timeZone: component.withoutTime || component.withoutTimezone ? undefined : zone,
    };
}

// The date's input is as wide as its container lets it, up to the field's `inputWidth`, which fits a date at 14 px. On a
// coarse pointer the text is 16 px.
export const INPUT_WIDTH = 'max-w-(--input-width) pointer-coarse:max-w-[calc(var(--input-width)*16/14)]';

export function inputWidth(component: DateTimePicker) {
    return { '--input-width': component.inputWidth ?? undefined };
}

// The calendar's popup, which a small touch screen shows as a sheet.
export const POPUP =
    'rounded-xl border border-border bg-popover text-sm text-popover-foreground shadow-md outline-hidden data-[presentation=sheet]:rounded-b-none';

export function describedByAll(...ids: (string | null | undefined | false)[]) {
    return ids.filter(Boolean).join(' ') || undefined;
}
