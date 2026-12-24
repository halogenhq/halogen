<script lang="ts">
    import type { Filter, FilterForm, FilterValue } from '@halogenhq/core';
    import { onMount } from 'svelte';
    import type { FilterTrigger } from '@/components/filters/filter-select';
    import { FiltersForm } from '@/components/filters/table-filters';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { cn } from '@/lib/cn';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    let {
        filter,
        value,
        labels,
        form: held,
        optionsUrl,
        label,
        defaultOpen = false,
        onChange,
        onOpenChange,
        onOpenChangeComplete,
        trigger,
    }: {
        filter: Filter;
        value: FilterValue | undefined;
        labels: Record<string, string>;
        form?: FilterForm;
        optionsUrl: string;
        label: string;
        defaultOpen?: boolean;
        onChange: (value: FilterValue | undefined) => void;
        onOpenChange?: (open: boolean) => void;
        onOpenChangeComplete?: (open: boolean) => void;
        trigger?: FilterTrigger;
    } = $props();

    const sheet = useIsBelow(() => 'sm');
    let open = $state(false);
    // A popover that mounts open leaves the focus where it was, so one that a menu asks for opens after it mounts.
    onMount(() => {
        open = defaultOpen;
    });
    let form = $state<FiltersForm>();
    function show(next: boolean) {
        open = next;
        onOpenChange?.(next);
    }
    // What the user wrote last may still wait for its delay, so closing submits it, which closes the popover.
    const change = (next: boolean) => (next || !form ? show(next) : form.submit());
</script>

<Popover bind:open={() => open, change} presentation={sheet.current ? 'sheet' : 'popover'} {onOpenChangeComplete}>
    <PopoverTrigger aria-label={label}>
        {#snippet render({ props })}
            {@render trigger?.({ props })}
        {/snippet}
    </PopoverTrigger>
    <PopoverContent
        class={cn(
            'responsive-dialog @container max-w-(--available-width) p-4',
            filter.component === 'QueryBuilder' ? 'w-2xl' : 'w-sm',
        )}
        align="start"
        aria-label={filter.label}
    >
        <FiltersForm
            bind:this={form}
            table={{ filters: [filter], filtersFormColumns: { default: 1 } }}
            values={value === undefined ? {} : { [filter.name]: value }}
            labels={{ [filter.name]: labels }}
            forms={held && { [filter.name]: held }}
            {optionsUrl}
            deferred={false}
            onApply={(values) => onChange(values[filter.name])}
            onApplied={() => show(false)}
        />
    </PopoverContent>
</Popover>
