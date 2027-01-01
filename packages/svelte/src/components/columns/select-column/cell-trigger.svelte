<script lang="ts">
    import type { Color } from '@halogenhq/core';
    import { ComboboxTrigger } from '@/components/ui/combobox';
    import CellButton from './cell-button.svelte';
    import Swatch from './swatch.svelte';

    // The column and its current choice name the button, as a filter's name its own, so speech input finds it by either.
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

<ComboboxTrigger {...props} aria-labelledby={`${id}-column ${id}-value`} aria-invalid={invalid}>
    {#snippet render({ props, state, children })}
        <CellButton {...props}>{@render children?.(state)}</CellButton>
    {/snippet}
    <span id={`${id}-column`} class="sr-only">{label}</span>
    <span class="flex min-w-0 items-center gap-1.5">
        <Swatch color={swatch} />
        <span id={`${id}-value`} class="truncate">{value}</span>
    </span>
</ComboboxTrigger>
