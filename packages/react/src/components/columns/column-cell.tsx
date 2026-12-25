import {
    cellState,
    isBuiltinColumn,
    type Column,
    type CustomColumn,
    type CustomColumnProps,
    type ResourceRecord,
} from '@halogenhq/core';
import {
    awaitsLazyState,
    cellDescription,
    isBlank,
    isCustomColumn,
    type CellEdit,
    type CellWrite,
} from '@halogenhq/core/table';
import type { ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import type { EditableColumn } from '@/components/columns/editable-cell';
import { ColorColumnCell } from '@/components/columns/color-column';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { LazyPlaceholder } from '@/components/columns/placeholder';
import { ProgressColumnCell } from '@/components/columns/progress-column';
import { SparklineColumnCell } from '@/components/columns/sparkline-column';
import { CELL_DESCRIPTION, CELL_ITEMS, TextColumnCell } from '@/components/columns/text-column';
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
// whole. A card draws its title's description itself, so its cell is `withoutDescription`.
export function ColumnCell({
    column,
    link,
    edit,
    truncate,
    withoutDescription,
    ...cell
}: Omit<ColumnCellProps<Column>, 'write'> & {
    link?: RowLinkWrapper;
    edit?: CellEdit | null;
    truncate?: boolean;
    withoutDescription?: boolean;
}) {
    const description = withoutDescription ? undefined : cellDescription(column, cell.record);
    const whole = (content: ReactNode) => (link ? link(content) : content);
    if (isCustomColumn(column))
        return <HostColumnCell column={column} link={link} description={description} {...cell} />;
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
            return (
                <TextColumnCell column={column} link={link} truncate={truncate} description={description} {...cell} />
            );
        case 'IconColumn':
            return whole(<IconColumnCell column={column} linked={!!link} {...cell} />);
        case 'ImageColumn':
            return whole(<ImageColumnCell column={column} {...cell} />);
        case 'ProgressColumn':
            return <ProgressColumnCell column={column} link={link} description={description} {...cell} />;
        case 'SparklineColumn':
            return whole(<SparklineColumnCell column={column} {...cell} />);
        case 'ColorColumn':
            return whole(<ColorColumnCell column={column} {...cell} />);
        case 'ToggleColumn':
        case 'CheckboxColumn':
        case 'SelectColumn':
        case 'TextInputColumn':
            // The controls load with the first table that edits its cells.
            return (
                <Suspense fallback={<PendingControl column={column} editable={!!edit} {...cell} />}>
                    <EditableCell column={column} edit={edit} {...cell} />
                </Suspense>
            );
    }
}

const PENDING_CONTROLS = {
    ToggleColumn: 'h-4.5 w-8 rounded-full',
    CheckboxColumn: 'size-4',
    TextInputColumn: 'h-7 w-32',
};

// Takes the width of the control that it stands for, by which the table decides how much room its titles get.
// A choice shows its label, with the room of its swatch before it and of the control's arrow at its end.
function PendingControl({ column, value, record, editable }: ColumnCellProps<EditableColumn> & { editable: boolean }) {
    if (column.component !== 'SelectColumn') return <Skeleton className={PENDING_CONTROLS[column.component]} />;
    const label = column.relationship
        ? cellState(record, column.name)?.label
        : column.options?.find((option) => option.value === String(value))?.label;
    return (
        <span className={cn('block truncate', cellState(record, column.name)?.color && 'ps-3.5', editable && 'pe-9')}>
            {label ?? (isBlank(value) ? (column.placeholder ?? '—') : String(value))}
        </span>
    );
}

function HostColumnCell({
    column,
    link,
    value,
    record,
    description,
}: Omit<ColumnCellProps<CustomColumn>, 'write'> & { link?: RowLinkWrapper; description?: string }) {
    if (awaitsLazyState(column, record)) return <LazyPlaceholder label={column.label} />;
    const own = cellState(record, column.name);
    const tooltip = own?.tooltip ?? column.tooltip;
    let content: ReactNode = (
        <HostComponent<CustomColumnProps>
            name={column.component}
            props={{ column, props: column.props, value, record }}
        />
    );
    if (tooltip) {
        content = (
            <Tip text={tooltip} className="relative hit-area cursor-default text-start" render={<span />}>
                {content}
            </Tip>
        );
    }
    if (link) content = link(content);
    if (!description) return content;
    return (
        <span className={cn('inline-flex flex-col', CELL_ITEMS)}>
            {content}
            <span data-cell-description="" className={cn('text-xs text-muted-foreground', CELL_DESCRIPTION)}>
                {description}
            </span>
        </span>
    );
}
