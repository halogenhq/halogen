<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import {
        CalendarGrid,
        CalendarHeading,
        CalendarMonthSelect,
        CalendarNext,
        CalendarPrevious,
        CalendarWeekday,
        CalendarWeekdays,
        CalendarWeeks,
        CalendarYearSelect,
    } from '@ui-sdk/svelte/calendar';
    import { buttonVariants } from '@/components/ui/button';
    import { CalendarDay } from '@/components/ui/calendar';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A date picker's calendar: its month and year, each a choice of its own, with Previous and Next around them, worded
    // in the panel's language, and the registry's days, each a small control that grows to the coarse pointer's hit size.
    // It sits in a date picker's popup, whose root holds the calendar's state.
    let { class: className }: { class?: string } = $props();
    const t = useTranslator();
    const arrow = cn(
        buttonVariants({ variant: 'ghost' }),
        'z-10 size-(--cell-size) p-0 select-none data-disabled:opacity-50 rtl:[&_svg]:rotate-180',
    );
</script>

{#snippet choice(Select: typeof CalendarMonthSelect | typeof CalendarYearSelect, label: string)}
    <!-- The browser's own list, under the text of what it holds. -->
    <Select aria-label={label} class="absolute inset-0 cursor-pointer appearance-none bg-popover opacity-0">
        {#snippet render({ props, state })}
            <span
                class="relative rounded-(--cell-radius) border border-transparent hover:bg-accent has-focus-visible:border-ring has-focus-visible:ring-3 has-focus-visible:ring-ring/50"
            >
                <span
                    aria-hidden="true"
                    class="flex h-[calc(var(--cell-size)-2px)] items-center ps-0.5 text-sm font-medium select-none"
                >
                    {state.options.find((option) => option.value === state.value)?.label ?? state.value}
                    <ChevronDownIcon class="size-3 text-muted-foreground" />
                </span>
                <select {...props}>
                    {#each state.options as option (option.value)}
                        <option
                            value={String(option.value)}
                            disabled={option.disabled}
                            selected={option.value === state.value}
                        >
                            {option.label}
                        </option>
                    {/each}
                </select>
            </span>
        {/snippet}
    </Select>
{/snippet}

<div
    data-slot="calendar"
    class={cn('relative w-fit p-2', className)}
    style:--cell-size="calc(var(--spacing) * 7)"
    style:--cell-radius="var(--radius-md)"
>
    <div class="absolute inset-x-2 top-2 flex items-center justify-between gap-1">
        <CalendarPrevious aria-label={t('forms.fields.date.previous_month')} class={arrow}>
            <ChevronLeftIcon class="size-4 rtl:rotate-180" aria-hidden="true" />
        </CalendarPrevious>
        <CalendarNext aria-label={t('forms.fields.date.next_month')} class={arrow}>
            <ChevronRightIcon class="size-4 rtl:rotate-180" aria-hidden="true" />
        </CalendarNext>
    </div>
    <div class="mb-4 flex h-(--cell-size) w-full items-center justify-center px-(--cell-size)">
        <!-- Announces the month as it changes. -->
        <CalendarHeading class="sr-only" />
        {@render choice(CalendarMonthSelect, t('forms.fields.date.month'))}
        {@render choice(CalendarYearSelect, t('forms.fields.date.year'))}
    </div>
    <CalendarGrid class="w-full border-collapse">
        <CalendarWeekdays class="[&>tr]:flex">
            {#snippet children(index)}
                <CalendarWeekday
                    {index}
                    class="flex-1 rounded-(--cell-radius) text-xs font-normal text-muted-foreground select-none"
                >
                    {#snippet children(state)}{state.label.slice(0, 2)}{/snippet}
                </CalendarWeekday>
            {/snippet}
        </CalendarWeekdays>
        <CalendarWeeks class="[&>tr]:mt-2 [&>tr]:flex [&>tr]:w-full [&>tr>td]:flex-1">
            {#snippet children(cell)}<CalendarDay value={cell.date} />{/snippet}
        </CalendarWeeks>
    </CalendarGrid>
</div>
