import {
    cellState,
    isBuiltinColumn,
    type Column,
    type CustomColumn,
    type CustomColumnProps,
    type ResourceRecord,
} from '@halogenhq/core';
import { awaitsLazyState, isCustomColumn } from '@halogenhq/core/table';
import { type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import type { CellEdit, CellWrite } from '@/components/columns/cell-write';
import { ColorColumnCell } from '@/components/columns/color-column';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { isBlank, LazyPlaceholder } from '@/components/columns/placeholder';
import { ProgressColumnCell } from '@/components/columns/progress-column';
import { SparklineColumnCell } from '@/components/columns/sparkline-column';
import { CELL_DESCRIPTION, CELL_ITEMS, TextColumnCell, valueText } from '@/components/columns/text-column';
import { HostComponent } from '@/components/host-component';
import { Tip } from '@/components/patterns/tip';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { lazyExport } from '@/lib/lazy';

const EditableCell = lazyExport(() => import('@/components/columns/editable-cell'), 'EditableCell');

// A cell that the user may not change has no `write`.
export type ColumnCellProps<C> = { column: C; value: unknown; record: ResourceRecord; write?: CellWrite | null };

export type RowLinkWrapper = (content: ReactNode) => ReactNode;

// `link` wraps a text or a progress cell's value, which its description and buttons stay out of, and any other cell
// whole.
export function ColumnCell({
    column,
    link,
    edit,
    truncate,
    ...cell
}: Omit<ColumnCellProps<Column>, 'write'> & { link?: RowLinkWrapper; edit?: CellEdit | null; truncate?: boolean }) {
    const whole = (content: ReactNode) => (link ? link(content) : content);
    if (isCustomColumn(column)) return <HostColumnCell column={column} link={link} {...cell} />;
    if (!isBuiltinColumn(column)) {
        const { name, label, sortable, searchable, toggleable } = column;
        return (
            <TextColumnCell
                column={{ name, label, sortable, searchable, toggleable }}
                link={link}
                truncate={truncate}
                {...cell}
            />
        );
    }
    switch (column.component) {
        case 'TextColumn':
            return <TextColumnCell column={column} link={link} truncate={truncate} {...cell} />;
        case 'IconColumn':
            return whole(<IconColumnCell column={column} linked={!!link} {...cell} />);
        case 'ImageColumn':
            return whole(<ImageColumnCell column={column} {...cell} />);
        case 'ProgressColumn':
            return <ProgressColumnCell column={column} link={link} {...cell} />;
        case 'SparklineColumn':
            return whole(<SparklineColumnCell column={column} {...cell} />);
        case 'ColorColumn':
            return whole(<ColorColumnCell column={column} {...cell} />);
        case 'ToggleColumn':
        case 'CheckboxColumn':
        case 'SelectColumn':
        case 'TextInputColumn':
            // The controls load with the first table that edits its cells, and a bar holds their place meanwhile.
            return (
                <Suspense fallback={<Skeleton className="h-control-sm w-16" />}>
                    <EditableCell column={column} edit={edit} {...cell} />
                </Suspense>
            );
    }
}

function HostColumnCell({
    column,
    link,
    value,
    record,
}: Omit<ColumnCellProps<CustomColumn>, 'write'> & { link?: RowLinkWrapper }) {
    if (awaitsLazyState(column, record)) return <LazyPlaceholder label={column.label} />;
    const own = cellState(record, column.name);
    const tooltip = own?.tooltip ?? column.tooltip;
    const description = own?.description ?? (column.description ? record[column.description] : undefined);
    let content: ReactNode = (
        <HostComponent<CustomColumnProps> name={column.component} props={{ column, value, record }} />
    );
    if (tooltip) {
        content = (
            <Tip text={tooltip} className="relative hit-area cursor-default text-start" render={<span />}>
                {content}
            </Tip>
        );
    }
    if (link) content = link(content);
    if (isBlank(description)) return content;
    return (
        <span className={cn('inline-flex flex-col', CELL_ITEMS)}>
            {content}
            <span data-cell-description="" className={cn('text-xs text-muted-foreground', CELL_DESCRIPTION)}>
                {valueText(description)}
            </span>
        </span>
    );
}
