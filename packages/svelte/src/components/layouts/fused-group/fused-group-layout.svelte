<script lang="ts">
    import type { FusedGroup } from '@halogenhq/core';
    import { describedBy, groupField } from '@halogenhq/core/form-control';
    import type { Snippet } from 'svelte';
    import { Placeholder } from '@/components/columns/placeholder';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { FieldSet } from '@/components/ui/field';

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
    const id = $props.id();
    const field = $derived(groupField(component, readOnly));
</script>

<FieldSet class="min-w-0 gap-2" aria-describedby={describedBy(field, id)}>
    <FieldHeading component={field} {id} legendId={`${id}-legend`} />
    {#if readOnly && blank}
        <p class="text-sm"><Placeholder /></p>
    {:else}
        <div data-slot="fused-group" class="fused-group [&_[data-slot=field-error]]:sr-only">{@render children()}</div>
    {/if}
    <FieldHelperText component={field} {id} />
    {#if errors.length > 0}
        <ul aria-hidden="true" class="flex flex-col gap-1 text-sm text-destructive">
            {#each errors as error, index (index)}<li>{error}</li>{/each}
        </ul>
    {/if}
</FieldSet>
