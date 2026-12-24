<script module lang="ts">
    import type { MessageKey } from '@halogenhq/core';
    import type { DatePreset } from '@halogenhq/core/date-filter';

    const PRESET_LABELS: Record<DatePreset, MessageKey> = {
        today: 'table.filters.date.today',
        yesterday: 'table.filters.date.yesterday',
        last_7_days: 'table.filters.date.last_7_days',
        last_30_days: 'table.filters.date.last_30_days',
        this_month: 'table.filters.date.this_month',
        last_month: 'table.filters.date.last_month',
        this_year: 'table.filters.date.this_year',
    };
</script>

<script lang="ts">
    import {
        DATE_PRESETS,
        dateRange,
        joinEnd,
        presetRange,
        splitEnd,
        toDateRange,
        todayIn,
    } from '@halogenhq/core/date-filter';
    import type { FilterOf } from '@halogenhq/core/filters';
    import CalendarIcon from '@lucide/svelte/icons/calendar';
    import CheckIcon from '@lucide/svelte/icons/check';
    import {
        createDatePickerController,
        DatePicker,
        DatePickerContent,
        DatePickerPreset,
        DatePickerTrigger,
        type DatePickerValue,
    } from '@ui-sdk/svelte/date-picker';
    import { DateInput, POPUP } from '@/components/fields/date-time-picker';
    import TimeBox from '@/components/fields/time-box.svelte';
    import type { FilterProps } from '@/components/filters/filter-select';
    import { Button } from '@/components/patterns/button';
    import CalendarMonths from '@/components/patterns/calendar-months.svelte';
    import { Field, FieldLabel } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // The calendar picks both ends, so a range that the query string leaves open at one shows in the filter's chip alone.
    let { filter, value, labelId, onChange }: FilterProps<FilterOf<'DateFilter'>> = $props();

    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const controller = createDatePickerController();
    let row = $state<HTMLElement | null>(null);
    const id = $props.id();
    const today = $derived(todayIn(timeZone.current));
    const range = $derived.by(() => {
        const [from, until] = dateRange(value).map(splitEnd);
        return { from, until };
    });
    const picked = $derived.by<DatePickerValue>(() => {
        const { from, until } = range;
        return from.date && until.date ? [from.date, until.date] : null;
    });
    const hasTime = $derived(filter.time === true);
    // Each end is named by a label of its own, as a form's From and To are, not by its placeholder.
    const ends = $derived([
        {
            end: range.from,
            isEnd: false,
            id: `${id}-from`,
            label: t('table.filters.date.from'),
            timeLabel: t('table.filters.date.from_time'),
        },
        {
            end: range.until,
            isEnd: true,
            id: `${id}-until`,
            label: t('table.filters.date.until'),
            timeLabel: t('table.filters.date.until_time'),
        },
    ]);

    function changeDates(next: DatePickerValue) {
        const [start, last] = Array.isArray(next) ? next : [null, null];
        const { from, until } = range;
        onChange(toDateRange(joinEnd(start, from.time), joinEnd(last, until.time)));
    }

    function changeTime(isEnd: boolean, time: string | null) {
        const { from, until } = range;
        const start = joinEnd(from.date, isEnd ? from.time : time);
        const last = joinEnd(until.date, isEnd ? time : until.time);
        onChange(toDateRange(start, last));
    }
</script>

<DatePicker locale={locale.current} mode="range" value={picked} {today} {controller} onValueChange={changeDates}>
    <div class="@container/date-filter">
        <div
            class={cn('flex flex-col gap-2', hasTime ? '@lg/date-filter:flex-row' : '@xs/date-filter:flex-row')}
            bind:this={row}
            role="group"
            aria-labelledby={labelId}
        >
            {#each ends as part (part.id)}
                <Field class="min-w-0 flex-1">
                    <FieldLabel for={part.id}>{part.label}</FieldLabel>
                    <div class="flex min-w-0 gap-2">
                        <InputGroup class="flex-1">
                            <DateInput id={part.id} end={part.isEnd} />
                            <InputGroupAddon align="inline-end">
                                <!-- The picker's trigger is one part, the start's; the end's opens it too. -->
                                {#if part.isEnd}
                                    <InputGroupButton
                                        size="icon-xs"
                                        aria-haspopup="dialog"
                                        aria-label={t('forms.fields.date.choose', { label: part.label })}
                                        onclick={() => controller.toggle()}
                                    >
                                        <CalendarIcon aria-hidden="true" />
                                    </InputGroupButton>
                                {:else}
                                    <DatePickerTrigger
                                        aria-label={t('forms.fields.date.choose', { label: part.label })}
                                    >
                                        {#snippet render({ props, state, children })}
                                            <InputGroupButton size="icon-xs" variant="ghost" {...props}>
                                                {@render children?.(state)}
                                            </InputGroupButton>
                                        {/snippet}
                                        <CalendarIcon aria-hidden="true" />
                                    </DatePickerTrigger>
                                {/if}
                            </InputGroupAddon>
                        </InputGroup>
                        {#if hasTime}
                            <TimeBox
                                locale={locale.current}
                                aria-label={part.timeLabel}
                                granularity="minute"
                                value={part.end.time}
                                disabled={!part.end.date}
                                onValueChange={(time: string | null) => changeTime(part.isEnd, time)}
                            />
                        {/if}
                    </div>
                </Field>
            {/each}
        </div>
    </div>
    <DatePickerContent class={cn(POPUP, 'flex flex-col gap-2 p-2 sm:flex-row')} anchor={row}>
        <div
            class="flex flex-wrap gap-1 sm:w-40 sm:flex-col sm:flex-nowrap sm:border-e sm:pe-2"
            role="group"
            aria-label={t('table.filters.date.presets')}
        >
            {#each DATE_PRESETS as preset (preset)}
                <DatePickerPreset value={presetRange(preset, today)}>
                    {#snippet render({ props, state, children })}
                        <Button
                            class="group/preset justify-between data-[selected]:font-medium"
                            variant="ghost"
                            size="sm"
                            {...props}
                        >
                            {@render children?.(state)}
                        </Button>
                    {/snippet}
                    {t(PRESET_LABELS[preset])}
                    <CheckIcon class="invisible group-data-[selected]/preset:visible" aria-hidden="true" />
                </DatePickerPreset>
            {/each}
        </div>
        <CalendarMonths />
    </DatePickerContent>
</DatePicker>
