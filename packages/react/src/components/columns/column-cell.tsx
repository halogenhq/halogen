import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import { TextColumnCell } from '@/components/columns/text-column';
import type { BuiltinColumn, Column, ResourceRecord } from '@/types';

/** The props of a cell in `components/columns`: its column's schema, the record's value and the record. */
export type ColumnCellProps<C> = { column: C; value: unknown; record: ResourceRecord };

/**
 * Any column a table holds: a built-in, or one that no built-in renders, such as a plugin's, whose props are
 * untyped JSON.
 */
type AnyColumn = BuiltinColumn | Column;

const builtins: Record<BuiltinColumn['component'], true> = { TextColumn: true, IconColumn: true, ImageColumn: true };

function isBuiltin(column: AnyColumn): column is BuiltinColumn {
    return Object.hasOwn(builtins, column.component);
}

/** Renders a cell with its column's built-in, or as text when no built-in renders it. */
export function ColumnCell({ column, ...cell }: ColumnCellProps<AnyColumn>) {
    if (!isBuiltin(column)) {
        const { name, label, sortable, searchable, toggleable } = column;
        return <TextColumnCell column={{ name, label, sortable, searchable, toggleable }} {...cell} />;
    }
    switch (column.component) {
        case 'TextColumn':
            return <TextColumnCell column={column} {...cell} />;
        case 'IconColumn':
            return <IconColumnCell column={column} {...cell} />;
        case 'ImageColumn':
            return <ImageColumnCell column={column} {...cell} />;
    }
}
