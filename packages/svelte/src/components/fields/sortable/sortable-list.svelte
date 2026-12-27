<script lang="ts">
    import { sortableMessage, type SortableOptions } from '@halogenhq/core/sortable';
    import type { ComponentProps, Snippet } from 'svelte';
    import { useTranslator } from '@/lib/i18n';
    import { parts, type DrawnItem } from './parts';

    // Core's `sortable` primitive, whose keys `SortableInstructions` describe to screen readers. The `render` snippet
    // draws the list as another element, such as a table's body, and `children` its items in the `order` that a move
    // shows while an item is up.
    let {
        keys,
        orientation,
        onReorder,
        children: items,
        ...props
    }: Omit<ComponentProps<typeof parts.Root>, 'children' | 'render' | 'value' | 'message' | 'onValueChange'> & {
        // The keys of the items, in order.
        keys: string[];
        orientation?: SortableOptions['orientation'];
        render?: DrawnItem;
        // Runs once a move of the item `moved` drops.
        onReorder: (keys: string[], moved: string) => void;
        children: Snippet<[order: string[]]>;
    } = $props();
    const t = useTranslator();
    const message = $derived(sortableMessage(t));
</script>

<parts.Root {...props} value={keys} {orientation} {message} onValueChange={(next, { moved }) => onReorder(next, moved)}>
    {#snippet children(state)}{@render items(state.order)}{/snippet}
</parts.Root>
