<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { CalendarMonthSelect, CalendarYearSelect } from '@ui-sdk/svelte/calendar';

    let { kind }: { kind: 'month' | 'year' } = $props();

    const Select = $derived(kind === 'month' ? CalendarMonthSelect : CalendarYearSelect);
</script>

<Select aria-label={kind === 'month' ? 'Month' : 'Year'} class="absolute inset-0 bg-popover opacity-0">
    {#snippet render({ props, state, children })}
        <span
            class="relative rounded-(--cell-radius) border border-input has-focus:border-ring has-focus:ring-3 has-focus:ring-ring/50"
        >
            <select {...props}>{@render children?.(state)}</select>
            <span
                aria-hidden="true"
                class="flex h-6 items-center gap-1 rounded-(--cell-radius) pe-1 ps-1.5 text-sm font-medium select-none [&>svg]:size-3.5 [&>svg]:text-muted-foreground"
            >
                {state.options.find((option) => option.value === state.value)?.label ?? state.value}
                <ChevronDownIcon class="size-4" />
            </span>
        </span>
    {/snippet}
</Select>
