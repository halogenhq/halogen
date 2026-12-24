<script module lang="ts">
    import type { Alignment, Component } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';

    const STACKED = '@max-xl/rows:max-w-full @max-xl/rows:p-0';

    const CONTROL_ROW = 'flex h-8 items-center';

    // A text is aligned within its input, and a toggle or a checkbox within the cell. Stacked, each follows its label.
    const CELL_ALIGNMENTS: Record<Alignment, string> = {
        start: '',
        center: '@xl/rows:text-center @xl/rows:[&_input]:text-center @xl/rows:[&_[data-orientation=horizontal]]:justify-center @xl/rows:[&_[data-slot=field-content]]:flex-none',
        end: '@xl/rows:text-end @xl/rows:[&_input]:text-end @xl/rows:[&_[data-orientation=horizontal]]:justify-end @xl/rows:[&_[data-slot=field-content]]:flex-none',
    };

    const COLUMNS = gridColumns({});

    // The column's header shows the component's label, and screen readers hear it.
    function inCell(component: Component): Component {
        return { ...component, hiddenLabel: true } as Component;
    }
</script>

<script lang="ts">
    import { errorId } from '@halogenhq/core';
    import { RequiredMark } from '@/components/fields/field-label';
    import { ListItem } from '@/components/fields/item-list';
    import { SortableHandle } from '@/components/fields/sortable';
    import GridItems from '@/components/form/form-items/grid-items.svelte';
    import { FieldError } from '@/components/ui/field';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import RowActions from './row-actions.svelte';
    import { useRow, type RowProps } from './row.svelte';

    // A cell holds one of the item's components, across the whole cell. The handle and the actions sit in a box of the
    // inputs' height, at their top, on their middle. Where the table is too narrow for its columns, a row's cells wrap,
    // each under its column's label, and the handle and the actions take the line over them.
    let { row }: { row: RowProps } = $props();
    const shown = useRow(() => row);
    const component = $derived(row.component);
    const cells = $derived(
        component.children.map((child, index) => ({
            components: [inCell(child)],
            column: component.table?.[index],
        })),
    );
    const y = $derived(component.compact ? 'py-1' : 'py-2');
</script>

<ListItem value={row.itemKey} sortable={row.instructions !== undefined}>
    {#snippet render({ props, children, state })}
        <TableRow
            {...props}
            class="@max-xl/rows:relative @max-xl/rows:flex @max-xl/rows:flex-wrap @max-xl/rows:items-end @max-xl/rows:gap-x-2 @max-xl/rows:gap-y-3 @max-xl/rows:p-3"
        >
            {@render children?.(state)}
        </TableRow>
    {/snippet}
    {#if row.instructions}
        <TableCell
            class={cn(
                'w-0 pe-0 align-top @max-xl/rows:absolute @max-xl/rows:start-3 @max-xl/rows:top-3 @max-xl/rows:w-auto',
                y,
                STACKED,
            )}
        >
            <div class={CONTROL_ROW}>
                <SortableHandle value={row.itemKey} label={shown.heading} instructions={row.instructions} />
            </div>
        </TableCell>
    {/if}
    {#each cells as { components, column }, index (index)}
        <TableCell
            class={cn(
                'align-top',
                component.compact ? 'p-1' : 'px-2 py-2',
                CELL_ALIGNMENTS[column?.alignment ?? 'start'],
                STACKED,
                column?.width ? '@max-xl/rows:w-(--column-width)' : '@max-xl/rows:min-w-56 @max-xl/rows:flex-1',
            )}
            style={column?.width ? styleOf({ '--column-width': column.width }) : undefined}
        >
            {#if column && !column.hiddenHeaderLabel}
                <!-- Screen readers hear the field's own. -->
                <span aria-hidden="true" class="mb-1.5 hidden text-start text-sm font-medium @max-xl/rows:block">
                    {column.label}{#if column.required}<RequiredMark />{/if}
                </span>
            {/if}
            <GridItems {components} columns={COLUMNS} context={shown.context} />
        </TableCell>
    {/each}
    <!-- By its elements: spaces between the actions keep `:empty` from matching. -->
    <TableCell
        class={cn(
            'w-0 ps-0 align-top @max-xl/rows:-order-1 @max-xl/rows:w-full',
            !row.instructions && '@max-xl/rows:not-has-[>*>*,>:nth-child(2)]:hidden',
            y,
            STACKED,
        )}
    >
        <div class={cn(CONTROL_ROW, 'justify-end gap-1')}>
            <RowActions {row} item={shown.item} heading={shown.heading} />
        </div>
        {#if shown.error}<FieldError id={errorId(row.id)}>{shown.error}</FieldError>{/if}
    </TableCell>
</ListItem>
