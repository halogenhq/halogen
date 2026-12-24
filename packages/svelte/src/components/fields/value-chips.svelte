<script module lang="ts">
    // A chip that reorders takes the inset of the registry's own.
    export const CHIPS_BOX = 'has-data-[slot=sortable-item]:px-1';
</script>

<script lang="ts">
    import type { Snippet } from 'svelte';
    import { SortableInstructions, SortableList } from '@/components/fields/sortable';
    import { ComboboxValue } from '@/components/ui/combobox';
    import ValueChip from './value-chip.svelte';

    // The chips of what a multiple combobox holds, whose `children` draw a chip's text. A `reorderable` one has a
    // handle, which the pointer drags and the keyboard moves, and with `buttons` two arrows, for who can use neither.
    let {
        nameOf,
        removeLabel,
        reorderable = false,
        buttons = false,
        class: className,
        onReorder,
        children: text,
    }: {
        nameOf: (key: string) => string;
        // Nothing for a chip that stays.
        removeLabel?: (name: string) => string;
        reorderable?: boolean;
        buttons?: boolean;
        class?: string;
        onReorder: (keys: string[]) => void;
        children: Snippet<[value: string]>;
    } = $props();
    const instructions = $props.id();
</script>

{#snippet chips(keys: string[], chosen: string[])}
    {#each keys as key (key)}
        {@const name = nameOf(key)}
        <ValueChip
            value={key}
            {chosen}
            {name}
            removeLabel={removeLabel?.(name)}
            class={className}
            buttons={reorderable && buttons}
            instructions={reorderable ? instructions : undefined}
            {onReorder}
        >
            {@render text(key)}
        </ValueChip>
    {/each}
{/snippet}

<ComboboxValue>
    {#snippet children({ value })}
        {@const chosen = value as string[]}
        {#if reorderable}
            <SortableList keys={chosen} orientation="grid" class="contents" {onReorder}>
                {#snippet children(order)}{@render chips(order, chosen)}{/snippet}
            </SortableList>
        {:else}
            {@render chips(chosen, chosen)}
        {/if}
    {/snippet}
</ComboboxValue>
{#if reorderable}<SortableInstructions id={instructions} />{/if}
