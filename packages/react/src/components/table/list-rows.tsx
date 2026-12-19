import type { Column } from '@halogenhq/core';
import type { SortingState } from '@tanstack/react-table';
import type { ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import { DataTableGrid } from '@/components/table/data-table-grid';
import { ListCards } from '@/components/table/list-cards';
import { lazyExport } from '@/lib/lazy';

// The empty state shows only on some visits, so the list's first load leaves its code out.
const DataTableEmpty = lazyExport(() => import('@/components/table/data-table-empty'), 'DataTableEmpty');

type Props = Omit<ComponentProps<typeof DataTableGrid>, 'empty' | 'multiSort' | 'reordering'> & {
    cards: boolean;
    isEmpty: boolean;
    selectable: boolean;
    // The shown columns, which a card lists, and the one whose value links its record.
    columns: Column[];
    linkColumn: string | undefined;
    sorting: SortingState;
    reordering: { base: string } | undefined;
    emptyState: ComponentProps<typeof DataTableEmpty>;
};

// A list's records: as cards, or as the table's rows, with the empty state in their place.
export function ListRows({
    cards,
    isEmpty,
    selectable,
    columns,
    linkColumn,
    sorting,
    emptyState,
    reordering,
    ...grid
}: Props) {
    const empty = (
        <Suspense>
            <DataTableEmpty {...emptyState} />
        </Suspense>
    );
    if (cards)
        return (
            <ListCards
                resource={grid.resource}
                stateOf={grid.stateOf}
                runs={grid.runs}
                isEmpty={isEmpty}
                selectable={selectable}
                loading={grid.loading}
                columns={columns}
                linkColumn={linkColumn}
                isCollapsed={grid.isCollapsed}
                groupProps={grid.groupProps}
                empty={empty}
            />
        );
    return (
        <DataTableGrid
            {...grid}
            multiSort={sorting.length > 1 && columns.some((column) => column.name === sorting[0].id && column.sortable)}
            empty={empty}
            reordering={reordering}
        />
    );
}
