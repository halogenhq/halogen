<script lang="ts">
    import type { Color } from '@halogenhq/core';
    import { ComboboxTrigger } from '@/components/ui/combobox';
    import CellButton from './cell-button.svelte';
    import Swatch from './swatch.svelte';

    // The column names the button. Its current choice describes it, so a change of value doesn't rename the control.
    let {
        label,
        value,
        swatch,
        invalid,
        ...props
    }: {
        label: string;
        value: string;
        swatch: Color | undefined;
        invalid: boolean;
        [name: symbol]: unknown;
    } = $props();
    const id = $props.id();
</script>

<ComboboxTrigger {...props} aria-describedby={id} aria-invalid={invalid}>
    {#snippet render({ props, state, children })}
        <CellButton {...props}>{@render children?.(state)}</CellButton>
    {/snippet}
    <span class="sr-only">{label}</span>
    <span class="flex min-w-0 items-center gap-1.5">
        <Swatch color={swatch} />
        <span {id} aria-hidden="true" class="truncate">{value}</span>
    </span>
</ComboboxTrigger>
