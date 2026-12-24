<script lang="ts">
    import { errorId, type DateTimePicker, type FieldProps } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
    import TimeControl from '@/components/fields/time-control.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import CalendarPicker from './calendar-picker.svelte';
    import { describedByAll, usePickerParts, usePickerZone, useZoneNote } from './parts.svelte';
    import ZoneNote from './zone-note.svelte';

    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<DateTimePicker> =
        $props();

    const zone = usePickerZone(() => component);
    const picker = usePickerParts(
        () => component,
        () => value,
        (next) => onChange(next),
        () => zone.current,
    );
    const note = useZoneNote(
        () => component,
        () => picker.parts,
        () => zone.current,
        () => id,
    );
    const labelInside = useLabelInside(() => component);
    const describedBy = $derived(describedByAll(note.current.zoneId, ariaDescribedBy));
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    {#if !labelInside.current}<FieldHeading {id} {component} />{/if}
    <!-- The date, the time and the zone sit in a row that wraps in a narrow column, such as an aside's. -->
    <div data-slot="date-time" class="flex flex-wrap items-center gap-2">
        <CalendarPicker
            {id}
            {component}
            label={component.label}
            labelInside={labelInside.current}
            value={picker.parts.date}
            {describedBy}
            invalid={!!error}
            {disabled}
            zone={zone.current}
            onChange={(date) => picker.change({ ...picker.parts, date })}
            {onBlur}
        />
        {#if !component.withoutTime}
            <TimeControl
                {component}
                label={component.label}
                value={picker.parts.time}
                {describedBy}
                invalid={!!error}
                {disabled}
                onChange={(time) => picker.change({ ...picker.parts, time })}
                {onBlur}
            />
        {/if}
        {#if note.current.offset}<ZoneNote id={note.current.zoneId!} offset={note.current.offset} />{/if}
    </div>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
