<script lang="ts">
    import { sameJson, type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
    import { isListed } from '@halogenhq/core/filters';
    import { untrack } from 'svelte';
    import FilterPopover from '@/components/filters/filter-popover.svelte';
    import type { FilterTrigger } from '@/components/filters/filter-select';
    import SelectFilter from '@/components/filters/select-filter.svelte';
    import TernaryFilter from '@/components/filters/ternary-filter.svelte';

    // One filter behind a button of its own, which applies as it changes: a list of choices opens by itself, and any other
    // control in a popover, or in a bottom sheet on a phone. `trigger` draws the button, which `label` names.
    let {
        filter,
        value,
        labels,
        form,
        optionsUrl,
        label,
        defaultOpen,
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

    // What the list was last asked for, which its answer brings back.
    let draft = $state.raw(untrack(() => value));
    let seen = untrack(() => value);
    $effect.pre(() => {
        if (!sameJson(value, seen)) draft = value;
        seen = value;
    });
    function change(next: FilterValue | undefined) {
        draft = next;
        onChange(next);
    }

    const listed = $derived(isListed(filter) ? filter : null);
    const control = $derived({
        value: draft,
        labels,
        optionsUrl,
        popup: {
            label,
            defaultOpen,
            onOpenChange,
            onOpenChangeComplete,
        },
    });
</script>

{#if listed?.component === 'SelectFilter'}
    <SelectFilter {...control} filter={listed} onChange={change} {trigger} />
{:else if listed}
    <TernaryFilter {...control} filter={listed} onChange={change} {trigger} />
{:else}
    <FilterPopover
        {filter}
        {value}
        {labels}
        {form}
        {optionsUrl}
        {label}
        {defaultOpen}
        {onChange}
        {onOpenChange}
        {onOpenChangeComplete}
        {trigger}
    />
{/if}
