import type { DateTimePicker } from '@halogenhq/core';
import { MIDNIGHT, partsOf, wireOf, zoneNote, type Parts } from '@halogenhq/core/date-time';
import type { FormDataConvertible } from '@inertiajs/core';
import { getContext } from 'svelte';
import { ZONE_CONTEXT, type SharedZone } from '@/components/fields/zone-context';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { styleOf } from '@/lib/style';
import type { Current } from '@/lib/use-snapshot.svelte';

export function usePickerZone(component: () => DateTimePicker): Current<string> {
    const panelZone = useTimeZone();
    return {
        get current() {
            return component().timezone ?? panelZone.current;
        },
    };
}

// A date picked without a time takes midnight, and a time picked without a date waits for one, unwritten.
export function usePickerParts(
    component: () => DateTimePicker,
    value: () => FormDataConvertible,
    onChange: (value: FormDataConvertible) => void,
    zone: () => string,
) {
    const wire = $derived.by(() => {
        const current = value();
        return typeof current === 'string' ? current : '';
    });
    // What the picker wrote. A value that it didn't write, such as a reset one, replaces what it shows.
    let picked = $state.raw<{ wire: string; parts: Parts }>();
    const parts = $derived(picked?.wire === wire ? picked.parts : partsOf(wire, component(), zone()));

    return {
        get parts() {
            return parts;
        },
        change: (next: Parts) => {
            const before = wire;
            const written = wireOf(next, component(), zone(), before);
            picked = {
                wire: written ?? '',
                parts:
                    next.date !== null && next.time === null && !component().withoutTime
                        ? { ...next, time: MIDNIGHT }
                        : next,
            };
            if ((written ?? '') !== before) onChange(written);
        },
    };
}

type ZoneNote = { offset: ReturnType<typeof zoneNote>; zoneId?: string };

// The zone beside an input, unless the input's grid says it once for several.
export function useZoneNote(
    component: () => DateTimePicker,
    parts: () => Parts,
    zone: () => string,
    id: () => string,
): Current<ZoneNote> {
    const shared = getContext<SharedZone | undefined>(ZONE_CONTEXT);
    const locale = useFormattingLocale();
    const note = $derived.by((): ZoneNote => {
        const offset = zoneNote(component(), parts(), zone(), locale.current);
        if (!offset) return { offset: null };
        const around = shared?.current;
        if (around && around.timezone === (component().timezone ?? null)) return { offset: null, zoneId: around.id };
        return { offset, zoneId: `${id()}-time-zone` };
    });
    return {
        get current() {
            return note;
        },
    };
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
    return component.inputWidth ? styleOf({ '--input-width': component.inputWidth }) : undefined;
}

// The calendar's popup, which a small touch screen shows as a sheet.
export const POPUP =
    'rounded-xl border border-border bg-popover text-sm text-popover-foreground shadow-md outline-hidden data-[presentation=sheet]:rounded-b-none';

export function describedByAll(...ids: (string | null | undefined | false)[]) {
    return ids.filter(Boolean).join(' ') || undefined;
}
