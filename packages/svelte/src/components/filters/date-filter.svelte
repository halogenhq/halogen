<script module lang="ts">
    import { RANGE_LABELS } from '@halogenhq/core/date-filter';
</script>

<script lang="ts">
    import {
        DATE_RANGES,
        dateRange,
        joinEnd,
        namedRange,
        splitEnd,
        toDateRange,
        todayIn,
    } from '@halogenhq/core/date-filter';
    import type { FilterOf } from '@halogenhq/core/filters';
    import CalendarIcon from '@lucide/svelte/icons/calendar';
    import CheckIcon from '@lucide/svelte/icons/check';
    import { firstDayOfWeek } from '@ui-sdk/core/date';
    import {
        createDatePickerController,
        DatePicker,
        DatePickerContent,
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
        const [from, until] = dateRange(value, today, firstDayOfWeek(locale.current)).map(splitEnd);
        return { from, until };
    });
    const picked = $derived.by<DatePickerValue>(() => {
        const { from, until } = range;
        return from.date && until.date ? [from.date, until.date] : null;
    });
    const named = $derived(namedRange(value));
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
    <DatePickerContent
        class={cn(POPUP, 'flex max-h-(--available-height) flex-col gap-2 overflow-y-auto p-2 sm:flex-row')}
        anchor={row}
    >
        <div
            class="flex flex-wrap gap-1 sm:grid sm:w-72 sm:grid-flow-col sm:grid-cols-2 sm:grid-rows-8 sm:border-e sm:pe-2"
            role="group"
            aria-label={t('table.filters.date.presets')}
        >
            {#each DATE_RANGES as option (option)}
                <Button
                    class="group/range justify-between aria-pressed:font-medium"
                    variant="ghost"
                    size="sm"
                    aria-pressed={option === named}
                    onclick={() => {
                        onChange(option);
                        controller.close();
                    }}
                >
                    {t(RANGE_LABELS[option])}
                    <CheckIcon class="invisible group-aria-pressed/range:visible" aria-hidden="true" />
                </Button>
            {/each}
        </div>
        <CalendarMonths />
    </DatePickerContent>
</DatePicker>
