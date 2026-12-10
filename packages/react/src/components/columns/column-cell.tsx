import type { BuiltinColumn, Column, CustomColumn, CustomColumnProps, ResourceRecord } from '@halogenhq/core';
import { lazy, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import type { CellEdit, CellWrite } from '@/components/columns/cell-write';
import { ColorColumnCell } from '@/components/columns/color-column';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { TextColumnCell } from '@/components/columns/text-column';
import { HostComponent } from '@/components/host-component';
import { Skeleton } from '@/components/ui/skeleton';

const EditableCell = lazy(() =>
    import('@/components/columns/editable-cell').then((module) => ({ default: module.EditableCell })),
);

/**
 * The props of a cell in `components/columns`: its column's schema, the record's value and the record, and for an
 * editable column, the write of its value, which a cell that the user may not change has none of.
 */
export type ColumnCellProps<C> = { column: C; value: unknown; record: ResourceRecord; write?: CellWrite | null };

/**
 * Any column a table holds: a built-in, or one that no built-in renders, such as a plugin's, whose props are
 * untyped JSON.
 */
type AnyColumn = BuiltinColumn | Column;

const builtins: Record<BuiltinColumn['component'], true> = {
    TextColumn: true,
    IconColumn: true,
    ImageColumn: true,
    ColorColumn: true,
    ToggleColumn: true,
    CheckboxColumn: true,
    SelectColumn: true,
    TextInputColumn: true,
};

/** The columns whose cells write their record. */
const editables = new Set<string>(['ToggleColumn', 'CheckboxColumn', 'SelectColumn', 'TextInputColumn']);

/** Whether the column's cells write their record, which holds no link and takes its own clicks. */
export function isEditableColumn(column: AnyColumn) {
    return editables.has(column.component);
}

function isBuiltin(column: AnyColumn): column is BuiltinColumn {
    return Object.hasOwn(builtins, column.component);
}

/** A column whose cells a component of the host's asset module renders (`halogen::custom::CustomColumn`). */
function isCustomColumn(column: AnyColumn): column is CustomColumn {
    return !isBuiltin(column) && column.custom === 'column';
}

/** Wraps what names the record in a cell in its row's link. */
export type RowLinkWrapper = (content: ReactNode) => ReactNode;

/**
 * Renders a cell with its column's built-in, or the component that the host's asset module registers for it, or as
 * text when neither renders it. `link` wraps a text cell's value in its row's link, which its description and buttons
 * stay out of, and any other cell whole. An editable column's cell writes to `edit`, and only shows its value without
 * one. A `truncate` text cell keeps to one line, cut with an ellipsis.
 */
export function ColumnCell({
    column,
    link,
    edit,
    truncate,
    ...cell
}: Omit<ColumnCellProps<AnyColumn>, 'write'> & { link?: RowLinkWrapper; edit?: CellEdit | null; truncate?: boolean }) {
    const whole = (content: ReactNode) => (link ? link(content) : content);
    if (isCustomColumn(column)) {
        return whole(<HostComponent<CustomColumnProps> name={column.component} props={{ column, ...cell }} />);
    }
    if (!isBuiltin(column)) {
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
        case 'ColorColumn':
            return whole(<ColorColumnCell column={column} {...cell} />);
        case 'ToggleColumn':
        case 'CheckboxColumn':
        case 'SelectColumn':
        case 'TextInputColumn':
            // The controls load with the first table that edits its cells, and a bar holds their place meanwhile.
            return (
                <Suspense fallback={<Skeleton className="h-(--control-h-sm) w-16" />}>
                    <EditableCell column={column} edit={edit} {...cell} />
                </Suspense>
            );
    }
}
