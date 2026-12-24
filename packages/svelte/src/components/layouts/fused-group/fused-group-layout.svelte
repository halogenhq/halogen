<script lang="ts">
    import type { FusedGroup } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { Placeholder } from '@/components/columns/placeholder';
    import { ENTRY_LABEL } from '@/components/entries/entry-label';
    import { FieldLegend, FieldSet } from '@/components/ui/field';
    import { cn } from '@/lib/cn';

    // Each field reads its own error from its control, through `aria-describedby`, so the list of errors under the box
    // is for sighted users. Read-only, the group is one value, so a group without any shows one placeholder.
    let {
        component,
        errors,
        readOnly = false,
        blank = false,
        children,
    }: {
        component: FusedGroup;
        // In the fields' order.
        errors: string[];
        readOnly?: boolean;
        // Whether none of the fields has a value.
        blank?: boolean;
        children: Snippet;
    } = $props();
</script>

<!-- A fieldset's legend sits outside its flex gap, so the legend's own margin keeps the box a field's label gap below it,
level with the inputs of the fields beside the group. -->
<FieldSet class="min-w-0 gap-2">
    <FieldLegend variant="label" class={cn('mb-2', readOnly && ENTRY_LABEL)}>{component.label}</FieldLegend>
    {#if readOnly && blank}
        <p class="text-sm"><Placeholder /></p>
    {:else}
        <div data-slot="fused-group" class="fused-group [&_[data-slot=field-error]]:sr-only">{@render children()}</div>
    {/if}
    {#if errors.length > 0}
        <ul aria-hidden="true" class="flex flex-col gap-1 text-sm text-destructive">
            {#each errors as error, index (index)}<li>{error}</li>{/each}
        </ul>
    {/if}
</FieldSet>
