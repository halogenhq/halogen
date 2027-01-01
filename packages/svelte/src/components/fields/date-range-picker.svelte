<script module lang="ts">
    import type { DateTimePicker, FieldProps } from '@halogenhq/core';

    export type RangeEnd = FieldProps<DateTimePicker>;
</script>

<script lang="ts">
    import { errorId, type DateRangePicker } from '@halogenhq/core';
    import { calendarProps } from '@halogenhq/core/date-time';
    import CalendarIcon from '@lucide/svelte/icons/calendar';
    import {
        createDatePickerController,
        DatePicker,
        DatePickerContent,
        DatePickerTrigger,
    } from '@ui-sdk/svelte/date-picker';
    import { untrack } from 'svelte';
    import {
        DateInput,
        describedByAll,
        INPUT_WIDTH,
        inputWidth,
        POPUP,
        usePickerParts,
        usePickerZone,
        useZoneNote,
        ZoneNote,
    } from '@/components/fields/date-time-picker';
    import { FieldHeading, InsideLabel, useLabelInside } from '@/components/fields/field-label';
    import CalendarMonths from '@/components/patterns/calendar-months.svelte';
    import { Field, FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import TimeControl from './time-control.svelte';

    // One calendar picks both ends, so a range is whole or empty: a date typed at one end alone writes nothing, and once
    // its input is left the other end says that it is empty.
    let { component, start, end }: { component: DateRangePicker; start: RangeEnd; end: RangeEnd } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const controller = createDatePickerController();
    let row = $state<HTMLElement | null>(null);
    const zone = usePickerZone(() => start.component);
    const partsOfEnd = (field: () => RangeEnd) =>
        usePickerParts(
            () => field().component,
            () => field().value,
            (next) => field().onChange(next),
            () => zone.current,
        );
    const from = partsOfEnd(() => start);
    const to = partsOfEnd(() => end);
    const note = useZoneNote(
        () => start.component,
        () => from.parts,
        () => zone.current,
        () => start.id,
    );
    const helperId = $derived(component.helperText ? `${start.id}-range-description` : undefined);
    const legendId = $derived(`${start.id}-range`);
    const range = $derived.by((): [string, string] | null => {
        const [first, last] = [from.parts.date, to.parts.date];
        return first !== null && last !== null ? [first, last] : null;
    });

    // Which ends hold text, read when an input is left or committed with Enter, for the values the range showed then: a
    // range that the form resets shows its own ends again.
    const shown = $derived(`${start.value}|${end.value}`);
    let typed = $state.raw(untrack(() => ({ shown, start: false, end: false })));
    const lone = $derived(typed.shown === shown && range === null && typed.start !== typed.end);
    function readTyped() {
        const holds = (id: string) => !!row?.querySelector<HTMLInputElement>(`#${CSS.escape(id)}`)?.value;
        typed = { shown, start: holds(start.id), end: holds(end.id) };
    }

    const startInside = useLabelInside(() => start.component);
    const endInside = useLabelInside(() => end.component);
    const ends = $derived(
        [
            { field: start, picker: from, isEnd: false, labelInside: startInside.current },
            { field: end, picker: to, isEnd: true, labelInside: endInside.current },
        ].map((each) => {
            const { field, isEnd } = each;
            const { label } = field.component;
            const isEmpty = lone && (isEnd ? typed.start : typed.end);
            return {
                ...each,
                // Each end's button is named by its own field, as its input is: the range's label heads both.
                chooseLabel: t('forms.fields.date.choose', { label }),
                error: field.error ?? (isEmpty ? t('forms.fields.date.range_incomplete', { label }) : null),
                describedBy: describedByAll(
                    note.current.zoneId,
                    helperId,
                    field.ariaDescribedBy,
                    isEmpty && !field.error && errorId(field.id),
                ),
            };
        }),
    );

    function pick(next: unknown) {
        const [first, last] = Array.isArray(next) ? (next as (string | null)[]) : [null, null];
        from.change({ ...from.parts, date: first });
        to.change({ ...to.parts, date: last });
    }
</script>

<FieldSet
    aria-labelledby={legendId}
    data-halogen-field="DateRangePicker"
    data-halogen-state={start.error || end.error ? 'invalid' : 'valid'}
    data-invalid={!!(start.error || end.error)}
    class="gap-2"
>
    <FieldLegend id={legendId} variant="label" class={cn(component.hiddenLabel && 'sr-only')}>
        {component.label}
    </FieldLegend>
    <DatePicker
        {...calendarProps(start.component, zone.current)}
        mode="range"
        locale={locale.current}
        bind:value={() => range, pick}
        defaultMonth={from.parts.date?.slice(0, 7) as `${number}-${number}` | undefined}
        disabled={start.disabled && end.disabled}
        readOnly={start.component.readOnly ?? undefined}
        {controller}
    >
        <div bind:this={row} data-slot="date-range" class="flex flex-wrap items-start gap-x-3 gap-y-2">
            {#each ends as { field, picker, isEnd, labelInside, chooseLabel, error, describedBy } (field.id)}
                <Field
                    data-halogen-field="DateTimePicker"
                    data-halogen-state={error ? 'invalid' : 'valid'}
                    data-invalid={!!error}
                    class="w-auto min-w-0"
                >
                    {#if !labelInside}<FieldHeading id={field.id} component={field.component} />{/if}
                    <div data-slot="date-time" class="flex flex-wrap items-center gap-2">
                        <InputGroup class={INPUT_WIDTH} style={inputWidth(field.component)}>
                            {#if labelInside}<InsideLabel id={field.id} label={field.component.label} />{/if}
                            <DateInput
                                id={field.id}
                                end={isEnd}
                                required={field.component.required}
                                aria-invalid={!!error}
                                {describedBy}
                                onblur={() => {
                                    readTyped();
                                    field.onBlur?.();
                                }}
                                onkeydown={(event: KeyboardEvent) => event.key === 'Enter' && readTyped()}
                            />
                            <InputGroupAddon align="inline-end">
                                {#if isEnd}
                                    <!-- The picker's trigger is one part, the start's; the end's opens it too. -->
                                    <InputGroupButton
                                        size="icon-xs"
                                        aria-haspopup="dialog"
                                        aria-label={chooseLabel}
                                        disabled={field.disabled}
                                        onclick={() => controller.toggle()}
                                    >
                                        <CalendarIcon aria-hidden="true" />
                                    </InputGroupButton>
                                {:else}
                                    <DatePickerTrigger aria-label={chooseLabel}>
                                        {#snippet render({ props })}
                                            <InputGroupButton {...props} size="icon-xs" variant="ghost">
                                                <CalendarIcon aria-hidden="true" />
                                            </InputGroupButton>
                                        {/snippet}
                                    </DatePickerTrigger>
                                {/if}
                            </InputGroupAddon>
                        </InputGroup>
                        {#if !field.component.withoutTime}
                            <TimeControl
                                component={field.component}
                                label={field.component.label}
                                value={picker.parts.time}
                                {describedBy}
                                invalid={!!error}
                                disabled={field.disabled}
                                onChange={(time) => picker.change({ ...picker.parts, time })}
                                onBlur={field.onBlur}
                            />
                        {/if}
                        {#if isEnd && note.current.offset}
                            <ZoneNote id={note.current.zoneId!} offset={note.current.offset} />
                        {/if}
                    </div>
                    {#if error}<FieldError id={errorId(field.id)}>{error}</FieldError>{/if}
                </Field>
            {/each}
        </div>
        <DatePickerContent anchor={row} class={POPUP}><CalendarMonths /></DatePickerContent>
    </DatePicker>
    {#if component.helperText}<FieldDescription id={helperId}>{component.helperText}</FieldDescription>{/if}
</FieldSet>
