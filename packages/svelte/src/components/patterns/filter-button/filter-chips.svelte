<script lang="ts" generics="Chip extends FilterChip">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';
    import FilterChipList, { type FilterChip } from './filter-chip-list.svelte';

    // The indicators of the active filters, a chip each, whose button removes it, with `children` after them, such as a
    // Reset that removes them all.
    let {
        chips,
        editor,
        class: className,
        children,
    }: {
        chips: Chip[];
        // A button that opens what the chip says, in the label's place. It draws the label that it is given for a chip
        // that has none.
        editor?: Snippet<[Chip, Snippet]>;
        class?: string;
        children?: Snippet;
    } = $props();
</script>

{#if children}
    <div class={cn('flex flex-wrap items-center gap-2', className)}>
        <FilterChipList {chips} {editor} />
        {@render children()}
    </div>
{:else}
    <FilterChipList {chips} {editor} />
{/if}
