<script lang="ts">
    import { isBuiltin, type BuiltinComponent, type DateRangePicker } from '@halogenhq/core';
    import { getContext } from 'svelte';
    import { LABELS_INSIDE } from '@/components/fields/field-label';
    import { FieldLegend, FieldSet } from '@/components/ui/field';
    import ControlPlaceholder from './control-placeholder.svelte';
    import LabelledPlaceholder from './labelled-placeholder.svelte';

    type Picker = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

    let { component }: { component: DateRangePicker } = $props();
    const labelsInside = getContext<boolean | undefined>(LABELS_INSIDE) ?? false;
    const ends = $derived(
        component.children.filter((child): child is Picker => isBuiltin(child) && child.component === 'DateTimePicker'),
    );
</script>

<FieldSet class="gap-2">
    <FieldLegend variant="label" class={component.hiddenLabel ? 'sr-only' : undefined}>{component.label}</FieldLegend>
    <div aria-hidden="true" class="flex flex-wrap items-start gap-x-3 gap-y-2">
        {#each ends as { name, label } (name)}
            {#if labelsInside}
                <LabelledPlaceholder {label} />
            {:else}
                <div class="flex min-w-40 flex-col gap-1.5">
                    <span class="flex min-h-5 items-center text-sm font-medium">{label}</span>
                    <ControlPlaceholder />
                </div>
            {/if}
        {/each}
    </div>
</FieldSet>
