<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const HeaderTooltip = lazyPart(
        () => import('@/components/table/data-table-header-tooltip.svelte'),
        'HeaderTooltip',
    );
</script>

<script lang="ts">
    import type { ResourceRecord } from '@halogenhq/core';
    import { ariaSort, columnClass, isSelecting, SELECT, underGroupClass } from '@halogenhq/core/table';
    import { FlexRender, type Header } from '@tanstack/svelte-table';
    import { getContext } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import Suspense from '@/components/suspense.svelte';
    import { CELL, FixedWidth, SortIcon, useRows } from '@/components/table/data-table-cells';
    import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
    import { TableHead } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import type { ListFeatures } from '@/lib/table-features';
    import { cellStyles, HEAD_SURFACE, SELECT_CELL, type CellLayout } from './cell-styles';

    let {
        header,
        layout,
        levels,
        rowSpan,
        grouped,
        isFirst,
    }: {
        header: Header<ListFeatures, ResourceRecord, unknown>;
        layout: CellLayout;
        // How many columns sort the list.
        levels: number;
        rowSpan?: number;
        // Whether a row of groups stands above the names.
        grouped: boolean;
        isFirst: boolean;
    } = $props();
    const rows = useRows();
    const bar = getContext<SelectionPlace | undefined>(SELECTION_PLACE);

    const column = $derived(layout.schemaColumns.get(header.column.id));
    const styles = $derived(cellStyles(layout));
    const direction = $derived(header.column.getIsSorted());
    const sorts = $derived(header.column.getCanSort());
    const isEnd = $derived(column?.alignment === 'end');
    // The levels of a sort by more than one, for the eye: ARIA gives `aria-sort` to the first's header alone.
    const level = $derived(direction && levels > 1 ? header.column.getSortIndex() + 1 : null);
    // The selection bar covers the columns' names, which still head their cells for assistive technology, so the focus skips
    // their controls meanwhile.
    const tabIndex = $derived(bar?.shows && isSelecting(rows.selected) ? -1 : undefined);
</script>

<TableHead
    class={cn(
        CELL,
        'text-muted-foreground',
        HEAD_SURFACE,
        grouped && 'h-8',
        rowSpan && 'align-bottom',
        header.column.id === SELECT ? SELECT_CELL : columnClass(column),
        grouped && !rowSpan && !isFirst && underGroupClass(column),
        column?.wrapHeader && 'whitespace-normal',
        styles.pinnedClassName(header.column, 'z-4', ''),
    )}
    rowspan={rowSpan}
    data-column={column ? header.column.id : undefined}
    data-select-head={header.column.id === SELECT ? '' : undefined}
    {...styles.pinnedProps(header.column)}
    style={styles.cellStyle(header.column)}
    aria-sort={sorts || header.column.getSortIndex() === 0
        ? ariaSort(header.column.getSortIndex() === 0 && direction)
        : undefined}
>
    <!-- A name that spans the header's two rows stands in the height of the second. -->
    {#snippet body()}
        <FixedWidth width={column && styles.fixedWidth(header.column)}>
            <!-- The button's margin takes back its padding and border, so its label lines up with the cells below, and
                     the two stay within the cell's own padding, so that neighbours never overlap. An end-aligned label ends
                     the button, its arrows before it, so it lines up with the values' end whether the arrows show or not. -->
            {#if !header.isPlaceholder && sorts}
                <Button
                    class={cn(
                        'px-1.5',
                        isEnd ? '-me-1.75 flex-row-reverse' : '-ms-1.75',
                        direction && 'text-foreground',
                    )}
                    tabindex={tabIndex}
                    variant="ghost"
                    onclick={(event: MouseEvent) => header.column.getToggleSortingHandler()?.(event)}
                >
                    <FlexRender {header} />
                    <SortIcon {direction} />
                    {#if level}
                        <span class="text-xs text-muted-foreground tabular-nums" aria-hidden="true">{level}</span>
                    {/if}
                </Button>
            {:else if !header.isPlaceholder && direction}
                <!-- The list's own order may start with a column that the user can't sort by. -->
                <span
                    class={cn(
                        'inline-flex items-center gap-1.5 text-foreground [&_svg]:size-4',
                        isEnd && 'flex-row-reverse',
                    )}
                >
                    <FlexRender {header} />
                    <SortIcon {direction} />
                    {#if level}
                        <span class="text-xs text-muted-foreground tabular-nums" aria-hidden="true">{level}</span>
                    {/if}
                </span>
            {:else if !header.isPlaceholder}
                <FlexRender {header} />
            {/if}
            {#if column?.headerTooltip}
                <Suspense>
                    <HeaderTooltip text={column.headerTooltip} {tabIndex} />
                    {#snippet fallback()}
                        <span class="ms-1 inline-block size-3.5 align-middle"></span>
                    {/snippet}
                    {#snippet failed()}{/snippet}
                </Suspense>
            {/if}
        </FixedWidth>
    {/snippet}
    {#if rowSpan === undefined}
        {@render body()}
    {:else}
        <div class="min-h-8 content-center">{@render body()}</div>
    {/if}
</TableHead>
