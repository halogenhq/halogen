import type { Column } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import { DataTableGrid } from '@/components/table/data-table-grid';
import { ListCards } from '@/components/table/list-cards';
import type { HeadingLevel } from '@/components/table/list-frame';
import { lazyExport } from '@/lib/lazy';

// The empty state shows only on some visits, so the list's first load leaves its code out.
const DataTableEmpty = lazyExport(() => import('@/components/table/data-table-empty'), 'DataTableEmpty');

type Props = Omit<ComponentProps<typeof DataTableGrid>, 'empty' | 'reordering'> & {
    cards: boolean;
    isEmpty: boolean;
    selectable: boolean;
    // The shown columns, which a card lists, and the one whose value links its record.
    columns: Column[];
    linkColumn: string | undefined;
    reordering: { base: string } | undefined;
    emptyState: ComponentProps<typeof DataTableEmpty>;
    groupLevel: HeadingLevel;
    isBrief?: boolean;
};

// A list's records: as cards, or as the table's rows, with the empty state in their place.
export function ListRows({
    cards,
    isEmpty,
    selectable,
    columns,
    linkColumn,
    emptyState,
    reordering,
    groupLevel,
    isBrief,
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
                {...grid}
                isEmpty={isEmpty}
                selectable={selectable}
                columns={columns}
                linkColumn={linkColumn}
                empty={empty}
                groupLevel={groupLevel}
                isBrief={isBrief}
            />
        );
    return (
        <DataTableGrid
            {...grid}
            empty={empty}
            keepsHeader={emptyState.narrowed || !!emptyState.tab}
            reordering={reordering}
        />
    );
}
