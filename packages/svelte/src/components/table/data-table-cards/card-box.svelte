<script lang="ts">
    import type { RowState } from '@halogenhq/core/table';
    import { setContext, type Snippet } from 'svelte';
    import { presses, ROW, useRows } from '@/components/table/data-table-cells';
    import { Item } from '@/components/ui/item';
    import { cn } from '@/lib/cn';

    // A record's box, which takes the clicks of the card and draws alone as the selection changes. The click only widens the
    // target of the card's own link and checkbox, which take the keys.
    let {
        state: row,
        isCell = false,
        class: className,
        children,
    }: {
        state: RowState;
        // The one cell of a board's row, which carries the record's key, rather than an item of the cards' list.
        isCell?: boolean;
        class?: string;
        children: Snippet;
    } = $props();
    const rows = useRows();
    setContext(ROW, () => row);
    const isSelected = $derived(rows.selected.keys.has(row.key));
    const pressed = presses((event) => rows.click(event, row));
</script>

<Item
    class={cn(
        '@container group/card relative min-w-0 content-start bg-card data-[state=selected]:border-primary has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer [&_[data-cell-values]]:min-w-0 [&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full',
        rows.tint(row.record, 0),
        row.clicks && 'cursor-pointer',
        className,
    )}
    variant="outline"
>
    {#snippet render({ props, children })}
        <svelte:element
            this={isCell ? 'div' : 'li'}
            {...props}
            role={isCell ? 'gridcell' : undefined}
            data-record-row={isCell ? undefined : row.key}
            data-state={isSelected ? 'selected' : undefined}
            {@attach pressed}
        >
            {@render children?.()}
        </svelte:element>
    {/snippet}
    {@render children()}
</Item>
