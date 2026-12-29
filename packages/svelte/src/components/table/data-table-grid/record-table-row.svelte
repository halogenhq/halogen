<script lang="ts">
    import type { RowState } from '@halogenhq/core/table';
    import { setContext } from 'svelte';
    import { presses, ROW, RowExpansionPanel, useRows } from '@/components/table/data-table-cells';
    import { RecordRow } from '@/components/table/data-table-row';
    import type { ListRow } from '@/components/table/use-rows-context.svelte';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import type { CellLayout } from './cell-styles';
    import RowCells from './row-cells.svelte';

    // A record's row draws again only when what it shows changes, so a list that draws for its toolbar, a visit's loading or
    // a poll leaves the rows of the records that stay: `drawn` keeps its identity while its row does.
    let { drawn, layout }: { drawn: { row: ListRow; state: RowState; index: number }; layout: CellLayout } = $props();
    const rows = useRows();
    setContext(ROW, () => drawn.state);

    const isSelected = $derived(rows.selected.keys.has(drawn.state.key));
    const tree = $derived.by(() => {
        const place = drawn.state.tree;
        return (
            place && {
                'aria-level': place.level,
                'aria-posinset': place.position,
                'aria-setsize': place.size,
                'aria-expanded': place.isBranch ? place.isOpen : undefined,
            }
        );
    });
    const pressed = presses((event) => rows.click(event, drawn.state));
</script>

<!-- At least the density's row height. -->
<RecordRow
    class={cn(
        'group/row h-[2.5rem] group-data-[halogen-density=comfortable]/table:h-12 has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer',
        rows.tint(drawn.state.record, drawn.index),
        drawn.state.clicks && 'cursor-pointer',
    )}
    value={drawn.state.key}
    index={drawn.index}
    data-record-row={drawn.state.key}
    {...tree}
    data-state={isSelected ? 'selected' : undefined}
    data-halogen-table-row=""
    data-halogen-state={isSelected ? 'selected' : 'unselected'}
    aria-selected={drawn.state.canSelect ? isSelected : undefined}
    {@attach pressed}
>
    <RowCells row={drawn.row} {layout} tint={rows.tint(drawn.state.record, drawn.index, 'pinned')} />
</RecordRow>
{#if drawn.state.expanded}
    <TableRow class="hover:bg-transparent">
        <TableCell class="p-0" colspan={layout.columns.length}><RowExpansionPanel /></TableCell>
    </TableRow>
{/if}
