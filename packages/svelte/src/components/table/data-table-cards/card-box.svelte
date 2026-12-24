<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { ROW, useRows, type RowState } from '@/components/table/data-table-cells';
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
    const click = (event: MouseEvent) => rows.click(event, row);
</script>

<Item
    class={cn(
        '@container group/card relative min-w-0 bg-card data-[state=selected]:border-primary has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer [&_[data-cell-values]]:min-w-0 [&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full',
        rows.tint(row.record, 0),
        row.clicks && 'cursor-pointer',
        className,
    )}
    variant="outline"
>
    {#snippet render({ props, children })}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <svelte:element
            this={isCell ? 'div' : 'li'}
            {...props}
            role={isCell ? 'gridcell' : undefined}
            data-record-row={isCell ? undefined : row.key}
            data-state={isSelected ? 'selected' : undefined}
            onmousedown={click}
            onmouseup={click}
            onclick={click}
        >
            {@render children?.()}
        </svelte:element>
    {/snippet}
    {@render children()}
</Item>
